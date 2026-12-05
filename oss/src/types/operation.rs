use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use crate::client::ByteStream;
use crate::utils::{is_valid_bucket_name, is_valid_method, is_valid_object_name};
use crate::{AuthMethod, ClientError, Headers};
use bytes::Bytes;
use std::path::PathBuf;

/// Data source types accepted from the user; supports lazy upload.
pub enum BodyContent {
    File {
        path: PathBuf,
        len: u64,
        md5: Option<[u8; 16]>, // computed automatically
    },
    Bytes {
        data: Bytes,
        len: u64,
        md5: Option<[u8; 16]>, // computed automatically
    },
    Text {
        data: String,
        len: u64,
        md5: Option<[u8; 16]>, // computed automatically
    },
    Stream {
        stream: Arc<std::sync::Mutex<ByteStream>>,
        len: u64,
        md5: Option<[u8; 16]>, // optional
    },
}

impl Clone for BodyContent {
    /// Shallow copy: replayable sources clone their cheap data handles
    /// (`Bytes` is reference-counted), and a stream shares its handle (still
    /// consumed only once when sent).
    fn clone(&self) -> Self {
        match self {
            BodyContent::File { path, len, md5 } => BodyContent::File {
                path: path.clone(),
                len: *len,
                md5: *md5,
            },
            BodyContent::Bytes { data, len, md5 } => BodyContent::Bytes {
                data: data.clone(),
                len: *len,
                md5: *md5,
            },
            BodyContent::Text { data, len, md5 } => BodyContent::Text {
                data: data.clone(),
                len: *len,
                md5: *md5,
            },
            BodyContent::Stream { stream, len, md5 } => BodyContent::Stream {
                stream: stream.clone(),
                len: *len,
                md5: *md5,
            },
        }
    }
}

impl fmt::Debug for BodyContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BodyContent::File { path, len, md5: _ } => f
                .debug_struct("BodyContent::File")
                .field("path", path)
                .field("len", len)
                .finish(),
            BodyContent::Bytes { data, len, md5: _ } => f
                .debug_struct("BodyContent::Bytes")
                .field("data_len", &data.len())
                .field("len", len)
                .finish(),
            BodyContent::Text { data, len, md5: _ } => f
                .debug_struct("BodyContent::Text")
                .field("text_len", &data.len())
                .field("len", len)
                .finish(),
            BodyContent::Stream {
                stream: _,
                len,
                md5: _,
            } => f
                .debug_struct("BodyContent::Stream")
                .field("len", len)
                .finish(),
        }
    }
}

/// Adapts a `Send`-only stream into a `Send + Sync` stream, as required by
/// `reqwest::Body::wrap_stream`. Polling is synchronous; the mutex is never
/// held across an await point.
struct SyncStream<S>(std::sync::Mutex<S>);

impl<S: futures_util::Stream + Unpin> futures_util::Stream for SyncStream<S> {
    type Item = S::Item;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let mut inner = self.get_mut().0.lock().unwrap();
        std::pin::Pin::new(&mut *inner).poll_next(cx)
    }
}

impl BodyContent {
    pub async fn into_reqwest_body(self) -> Result<reqwest::Body, std::io::Error> {
        use futures_util::stream::StreamExt;

        fn wrap(stream: ByteStream) -> reqwest::Body {
            reqwest::Body::wrap_stream(SyncStream(std::sync::Mutex::new(stream)))
        }

        match self {
            BodyContent::File { path, .. } => {
                let file = tokio::fs::File::open(path).await?;
                let stream =
                    tokio_util::codec::FramedRead::new(file, tokio_util::codec::BytesCodec::new());
                let mapped = stream.map(|result| {
                    result
                        .map(|bytes| bytes.freeze())
                        .map_err(|e| Box::<dyn std::error::Error + Send + Sync>::from(e))
                });
                let byte_stream = ByteStream::new(mapped);
                Ok(wrap(byte_stream))
            }
            BodyContent::Bytes { data, .. } => {
                let stream = futures_util::stream::once(async { Ok(data) });
                let byte_stream = ByteStream::new(stream);
                Ok(wrap(byte_stream))
            }
            BodyContent::Text { data, .. } => {
                let stream =
                    futures_util::stream::once(async { Ok(Bytes::from(data.into_bytes())) });
                let byte_stream = ByteStream::new(stream);
                Ok(wrap(byte_stream))
            }
            BodyContent::Stream {
                stream,
                len: _,
                md5: _,
            } => {
                // Stream: take the shared stream out for sending. It is
                // consumed once (whoever sends first drains it).
                let mut guard = stream.lock().unwrap();
                let taken =
                    std::mem::replace(&mut *guard, ByteStream::new(futures_util::stream::empty()));
                Ok(wrap(taken))
            }
        }
    }
}

impl BodyContent {
    pub async fn from_file_path(
        path: impl Into<PathBuf>,
        len: u64,
        md5: Option<[u8; 16]>,
    ) -> Result<Self, std::io::Error> {
        let path = path.into();
        // Optional: verify len against the actual file size (not required).
        Ok(BodyContent::File { path, len, md5 })
    }

    pub fn from_bytes(data: impl Into<Bytes>, md5: Option<[u8; 16]>) -> Self {
        let data = data.into();
        let len = data.len() as u64;
        BodyContent::Bytes { data, len, md5 }
    }

    pub fn from_text(s: String, md5: Option<[u8; 16]>) -> Self {
        let len = s.len() as u64;
        BodyContent::Text { data: s, len, md5 }
    }

    pub fn from_stream(stream: ByteStream, len: u64, md5: Option<[u8; 16]>) -> Self {
        BodyContent::Stream {
            stream: Arc::new(std::sync::Mutex::new(stream)),
            len,
            md5,
        }
    }

    pub fn content_length(&self) -> Option<u64> {
        match self {
            BodyContent::File { len, .. } => Some(*len),
            BodyContent::Bytes { len, .. } => Some(*len),
            BodyContent::Text { len, .. } => Some(*len),
            BodyContent::Stream { len, .. } => Some(*len),
        }
    }

    pub fn content_md5(&self) -> Option<[u8; 16]> {
        match self {
            BodyContent::File { md5, .. } => *md5,
            BodyContent::Bytes { md5, .. } => *md5,
            BodyContent::Text { md5, .. } => *md5,
            BodyContent::Stream { md5, .. } => *md5,
        }
    }

    /// Returns true if the body can be sent more than once, which is
    /// required for retrying a request. Streams cannot be replayed.
    pub fn is_replayable(&self) -> bool {
        !matches!(self, BodyContent::Stream { .. })
    }

    /// Clones the body if it is replayable. Returns `None` for streams.
    pub fn try_clone(&self) -> Option<Self> {
        match self {
            BodyContent::File { path, len, md5 } => Some(BodyContent::File {
                path: path.clone(),
                len: *len,
                md5: *md5,
            }),
            BodyContent::Bytes { data, len, md5 } => Some(BodyContent::Bytes {
                data: data.clone(),
                len: *len,
                md5: *md5,
            }),
            BodyContent::Text { data, len, md5 } => Some(BodyContent::Text {
                data: data.clone(),
                len: *len,
                md5: *md5,
            }),
            BodyContent::Stream { .. } => None,
        }
    }
}

pub use crate::client::BodyStream;

#[derive(Default, Debug, Clone)]
pub struct OperationMetadata {
    values: HashMap<String, Vec<Arc<dyn Any + Send + Sync>>>,
}

impl OperationMetadata {
    pub fn new() -> Self {
        Self {
            values: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<&Arc<dyn Any + Send + Sync>> {
        if let Some(v) = self.values.get(key) {
            return v.first();
        }
        None
    }

    pub fn values(&self, key: &str) -> Option<&Vec<Arc<dyn Any + Send + Sync>>> {
        self.values.get(key)
    }

    pub fn add(&mut self, key: &str, value: Arc<dyn Any + Send + Sync>) {
        self.values.entry(key.to_string()).or_default().push(value);
    }

    pub fn set(&mut self, key: &str, value: Arc<dyn Any + Send + Sync>) {
        self.values.insert(key.to_string(), vec![value]);
    }

    pub fn has(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }
}

#[derive(Default, Clone)]
pub struct OperationInput {
    pub op_name: String,
    pub method: http::Method,
    pub headers: Headers,
    pub parameters: HashMap<String, String>,
    /// Request body content.
    pub body: Option<BodyContent>,
    pub bucket: Option<String>,
    /// Object name
    pub key: Option<String>,
    pub op_metadata: OperationMetadata,
}

/// The raw result of one operation invocation. Does not echo the input; the
/// caller keeps ownership of the input it passed in.
#[derive(Default)]
pub struct OperationOutput {
    pub status: http::StatusCode,
    pub headers: Headers,
    pub body: Option<BodyStream>,
    pub op_metadata: OperationMetadata,
}

impl std::fmt::Debug for OperationOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OperationOutput")
            .field("status", &self.status)
            .field("headers", &self.headers)
            .field("body", &"<stream>") // Don't print the stream itself
            .field("op_metadata", &self.op_metadata)
            .finish()
    }
}

impl crate::client::BodyDataReader for OperationOutput {
    fn take_body(&mut self) -> Option<crate::client::BodyStream> {
        self.body.take()
    }

    fn set_body(&mut self, body: Option<crate::client::BodyStream>) {
        self.body = body;
    }
}

// Clone: skip fields that cannot be cloned.
impl Clone for OperationOutput {
    fn clone(&self) -> Self {
        OperationOutput {
            status: self.status.clone(),
            headers: self.headers.clone(),
            body: None, // Streams cannot be cloned.
            op_metadata: self.op_metadata.clone(),
        }
    }
}

impl OperationInput {
    /// Validates the input fields of the `OperationInput` struct.
    ///
    /// # Returns
    ///
    /// Returns `Ok(())` if all input fields are valid.
    ///
    /// # Errors
    ///
    /// Returns an error if any of the input fields are invalid.
    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self
            .bucket
            .as_ref()
            .map_or(false, |b| !is_valid_bucket_name(b))
        {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "input.bucket is invalid",
            )));
        }
        if self
            .key
            .as_ref()
            .map_or(false, |b| !is_valid_object_name(b))
        {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "input.key is invalid",
            )));
        }
        if !is_valid_method(self.method.as_str()) {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "input.method is empty",
            )));
        }

        Ok(())
    }

    /// Retrieves the body content as a `String` from the `OperationInput`
    /// struct.
    ///
    pub fn get_body(&self) -> Option<String> {
        // Currently only returns the string representation of the body if it exists
        match &self.body {
            Some(BodyContent::Text { data, .. }) => Some(data.clone()),
            Some(BodyContent::Bytes { data, .. }) => {
                Some(String::from_utf8_lossy(data.as_ref()).to_string())
            }
            Some(BodyContent::Stream { .. }) => {
                // Streams cannot be materialized: the content may be large or unavailable.
                None
            }
            _ => None,
        }
    }
}

impl fmt::Debug for OperationInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OperationInput")
            .field("op_name", &self.op_name)
            .field("method", &self.method)
            .field("headers", &self.headers)
            .field("parameters", &self.parameters)
            .field("body", &self.body)
            .field("bucket", &self.bucket)
            .field("key", &self.key)
            .field("op_metadata", &self.op_metadata)
            .finish()
    }
}

/// Per-operation options that override the client-level defaults.
///
/// A small value object carrying per-request transport overrides, passed to
/// `Client::invoke_operation` and the internal engine (`ClientImpl`). Unset
/// fields fall back to the client configuration. Response handlers and other
/// callbacks travel on the operation metadata, not here.
#[derive(Debug, Clone, Default)]
pub struct OperationOptions {
    /// Maximum number of retry attempts for this request.
    pub retry_max_attempts: Option<u32>,
    /// Read/write timeout applied to a single request attempt.
    pub read_write_timeout: Option<Duration>,
    /// Authentication method (header or query) used to sign this request.
    pub auth_method: Option<AuthMethod>,
}

impl OperationOptions {
    /// Sets the maximum number of retry attempts for this request.
    pub fn with_retry_max_attempts(mut self, value: u32) -> Self {
        self.retry_max_attempts = Some(value);
        self
    }

    /// Sets the read/write timeout applied to a single request attempt.
    pub fn with_read_write_timeout(mut self, value: Duration) -> Self {
        self.read_write_timeout = Some(value);
        self
    }

    /// Sets the authentication method used to sign this request.
    pub fn with_auth_method(mut self, value: AuthMethod) -> Self {
        self.auth_method = Some(value);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operation_options_default() {
        let opts = OperationOptions::default();
        assert!(opts.retry_max_attempts.is_none());
        assert!(opts.read_write_timeout.is_none());
        assert!(opts.auth_method.is_none());
    }

    #[test]
    fn test_operation_options_builders() {
        let opts = OperationOptions::default()
            .with_retry_max_attempts(5)
            .with_read_write_timeout(Duration::from_secs(10))
            .with_auth_method(AuthMethod::Query);
        assert_eq!(opts.retry_max_attempts, Some(5));
        assert_eq!(opts.read_write_timeout, Some(Duration::from_secs(10)));
        assert_eq!(opts.auth_method, Some(AuthMethod::Query));
    }
}
