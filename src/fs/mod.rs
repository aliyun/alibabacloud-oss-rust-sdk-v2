//! Asynchronous file handles for OSS objects.

mod range;
mod reader;
#[cfg(test)]
mod tests;

use std::borrow::Cow;
use std::io::{self, SeekFrom};
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use tokio::io::ReadBuf;

use crate::client::Client;
use crate::models::{GetObjectRequest, HeadObjectRequest};
use crate::types::BoxError;
use crate::{Headers, OperationOptions};

use self::range::{Source, content_length, invalid_response};
use self::reader::Reader;

const DEFAULT_PREFETCH_CHUNK_SIZE: usize = 6 * 1024 * 1024;
const DEFAULT_PREFETCH_NUM: usize = 3;
const DEFAULT_PREFETCH_THRESHOLD: u64 = 20 * 1024 * 1024;
const DEFAULT_OUT_OF_ORDER_READ_THRESHOLD: usize = 3;

/// Options for opening a [`ReadOnlyFile`]; prefetch is disabled by default.
#[derive(Clone, Debug)]
pub struct OpenOptions {
    enable_prefetch: bool,
    chunk_size: usize,
    prefetch_num: usize,
    prefetch_threshold: u64,
    out_of_order_read_threshold: usize,
    version_id: Option<String>,
    operation_options: OperationOptions,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            enable_prefetch: false,
            chunk_size: DEFAULT_PREFETCH_CHUNK_SIZE,
            prefetch_num: DEFAULT_PREFETCH_NUM,
            prefetch_threshold: DEFAULT_PREFETCH_THRESHOLD,
            out_of_order_read_threshold: DEFAULT_OUT_OF_ORDER_READ_THRESHOLD,
            version_id: None,
            operation_options: OperationOptions::default(),
        }
    }
}

impl OpenOptions {
    /// Enables or disables concurrent prefetch for sequential reads.
    pub fn enable_prefetch(mut self, enabled: bool) -> Self {
        self.enable_prefetch = enabled;
        self
    }

    /// Sets the bytes per prefetched range; zero uses the default of 6 MiB.
    pub fn chunk_size(mut self, bytes: usize) -> Self {
        self.chunk_size = if bytes == 0 {
            DEFAULT_PREFETCH_CHUNK_SIZE
        } else {
            bytes
        };
        self
    }

    /// Sets the number of ranges in the prefetch window; zero uses the default of three.
    pub fn prefetch_num(mut self, count: usize) -> Self {
        self.prefetch_num = if count == 0 {
            DEFAULT_PREFETCH_NUM
        } else {
            count
        };
        self
    }

    /// Sets the sequential bytes required to start prefetch; defaults to 20 MiB,
    /// and zero starts immediately when possible.
    pub fn prefetch_threshold(mut self, bytes: u64) -> Self {
        self.prefetch_threshold = bytes;
        self
    }

    /// Sets how many out-of-order reads during prefetch trigger permanent
    /// single-stream fallback; zero uses the default of three.
    pub fn out_of_order_read_threshold(mut self, count: usize) -> Self {
        self.out_of_order_read_threshold = if count == 0 {
            DEFAULT_OUT_OF_ORDER_READ_THRESHOLD
        } else {
            count
        };
        self
    }

    /// Selects an object version; by default no version is specified.
    pub fn version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }

    /// Overrides client defaults for HEAD and every GET issued by the file.
    /// The file ignores `timeout_only` and uses the transport default when
    /// `read_write_timeout` is set to `Duration::MAX`.
    pub fn operation_options(mut self, mut options: OperationOptions) -> Self {
        options.timeout_only = false;
        if options.read_write_timeout == Some(std::time::Duration::MAX) {
            options.read_write_timeout = None;
        }
        self.operation_options = options;
        self
    }

    fn validate(&self) -> io::Result<()> {
        if self.enable_prefetch
            && (self.prefetch_num > 32
                || self
                    .chunk_size
                    .checked_mul(self.prefetch_num)
                    .is_none_or(|size| size > 64 * 1024 * 1024))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "prefetch supports at most 32 slots and 64 MiB per window",
            ));
        }
        Ok(())
    }
}

/// Metadata from the successful HEAD that opened the file.
#[derive(Clone, Debug)]
pub struct ObjectMetadata {
    headers: Headers,
    len: Option<u64>,
}

impl ObjectMetadata {
    /// The object's length, if the opening HEAD supplies it.
    pub fn content_length(&self) -> Option<u64> {
        self.len
    }

    /// The entity tag returned by the opening HEAD.
    pub fn etag(&self) -> Option<&str> {
        self.headers.get("ETag")
    }

    /// The version returned by the opening HEAD.
    pub fn version_id(&self) -> Option<&str> {
        self.headers.get("x-oss-version-id")
    }

    /// The response headers returned by the opening HEAD.
    pub fn headers(&self) -> &Headers {
        &self.headers
    }
}

/// An OSS object reader implementing Tokio and futures async read and seek traits.
/// Reads that fetch data require an ETag or Last-Modified header from the opening HEAD.
#[must_use]
pub struct ReadOnlyFile {
    metadata: ObjectMetadata,
    reader: Reader<'static>,
}

impl ReadOnlyFile {
    /// The metadata returned when this file was opened.
    pub fn metadata(&self) -> &ObjectMetadata {
        &self.metadata
    }

    pub(crate) async fn open(
        client: Client,
        bucket: &str,
        key: &str,
        options: &OpenOptions,
    ) -> Result<Self, BoxError> {
        let (metadata, reader) =
            open_object_reader(Cow::Owned(client), bucket, key, options).await?;
        Ok(Self { metadata, reader })
    }
}

impl std::fmt::Debug for ReadOnlyFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadOnlyFile")
            .field("len", &self.metadata.content_length())
            .field("position", &self.reader.position())
            .finish()
    }
}

pub(crate) async fn open_object_reader<'a>(
    client: Cow<'a, Client>,
    bucket: &str,
    key: &str,
    options: &OpenOptions,
) -> Result<(ObjectMetadata, Reader<'a>), BoxError> {
    options.validate()?;
    let mut head = HeadObjectRequest {
        bucket: Some(bucket.to_owned()),
        key: Some(key.to_owned()),
        version_id: options.version_id.clone(),
        ..Default::default()
    };
    // The client's byte offsets must remain in the same representation as the server's ranges.
    head.set_header("Accept-Encoding", "identity");
    let operation_options = options.operation_options.clone();
    let result = client
        .head_object_with_options(&head, operation_options.clone())
        .await?;
    if result.status() != 200 || result.headers().get("Content-Range").is_some() {
        return Err(invalid_response("opening a file requires a complete HEAD response").into());
    }
    let metadata = ObjectMetadata {
        len: content_length(result.headers())?,
        headers: result.headers().clone(),
    };
    let request = GetObjectRequest {
        bucket: head.bucket,
        key: head.key,
        version_id: head.version_id,
        common: head.common,
        ..Default::default()
    };
    let source = Source::new(client, request, operation_options, &metadata);
    let reader = Reader::new(source, options.clone(), metadata.len);
    Ok((metadata, reader))
}

impl tokio::io::AsyncRead for ReadOnlyFile {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.get_mut().reader.poll_read(cx, buf)
    }
}

impl tokio::io::AsyncSeek for ReadOnlyFile {
    fn start_seek(self: Pin<&mut Self>, pos: SeekFrom) -> io::Result<()> {
        self.get_mut().reader.seek(pos).map(|_| ())
    }

    fn poll_complete(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<u64>> {
        Poll::Ready(Ok(self.reader.position()))
    }
}

impl futures_util::io::AsyncRead for ReadOnlyFile {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        let mut buf = ReadBuf::new(buf);
        ready!(self.get_mut().reader.poll_read(cx, &mut buf))?;
        Poll::Ready(Ok(buf.filled().len()))
    }
}

impl futures_util::io::AsyncSeek for ReadOnlyFile {
    fn poll_seek(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        pos: SeekFrom,
    ) -> Poll<io::Result<u64>> {
        Poll::Ready(self.get_mut().reader.seek(pos))
    }
}
