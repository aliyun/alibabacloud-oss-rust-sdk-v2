use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::utils::{is_valid_bucket_name, is_valid_method, is_valid_object_name};
use crate::{ByteContent, ClientError, Headers};

use super::ResponseBody;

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
    /// Request body content: a shared descriptor that yields a fresh read
    /// cursor per HTTP attempt.
    pub body: Option<Arc<dyn ByteContent>>,
    pub bucket: Option<String>,
    /// Object name
    pub key: Option<String>,
    pub op_metadata: OperationMetadata,
}

/// The raw result of one operation invocation. Does not echo the input; the
/// caller keeps ownership of the input it passed in.
#[derive(Default)]
pub struct OperationOutput {
    /// The HTTP status code (e.g. 200, 204, 404), or `0` when no response was
    /// received.
    pub status: i32,
    pub headers: Headers,
    /// The body as the transport returned it: streamed for an operation marked
    /// with [`OPM_STREAM_RESPONSE`](crate::OPM_STREAM_RESPONSE), buffered
    /// otherwise.
    pub body: ResponseBody,
    pub op_metadata: OperationMetadata,
}

impl std::fmt::Debug for OperationOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OperationOutput")
            .field("status", &self.status)
            .field("headers", &self.headers)
            .field("body", &self.body)
            .field("op_metadata", &self.op_metadata)
            .finish()
    }
}

// Clone: skip fields that cannot be cloned.
impl Clone for OperationOutput {
    fn clone(&self) -> Self {
        OperationOutput {
            status: self.status,
            headers: self.headers.clone(),
            // A clone carries no body.
            body: ResponseBody::default(),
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
            .is_some_and(|b| !is_valid_bucket_name(b))
        {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "input.bucket is invalid",
            )));
        }
        if self.key.as_ref().is_some_and(|b| !is_valid_object_name(b)) {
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
}

impl std::fmt::Debug for OperationInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OperationInput")
            .field("op_name", &self.op_name)
            .field("method", &self.method)
            .field("headers", &self.headers)
            .field("parameters", &self.parameters)
            .field("body", &self.body.as_ref().map(|b| b.content_length()))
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
    /// Maximum number of attempts for this request, the first one included.
    ///
    /// `Some(0)` sends the request once without retrying; leave the field unset to
    /// use the client-level retryer.
    pub retry_max_attempts: Option<u32>,
    /// Read/write budget of one attempt: the span one read of the response body or
    /// one write of the request body is allowed to take without a chunk moving, and
    /// the wait for a response head of an attempt that hands its body out. An attempt
    /// that streams neither way is bounded by it from its send to its last byte. A
    /// [`timeout_only`](Self::timeout_only) attempt ignores this budget.
    pub read_write_timeout: Option<Duration>,
    /// Absolute span of one attempt, from its send to the last byte of its body. It
    /// covers a body handed out as a stream as well, and a large transfer over a slow
    /// link asks for a larger one. An attempt that streams neither way is bounded by
    /// the shorter of it and the read/write budget.
    pub timeout: Option<Duration>,
    /// Runs one attempt on its [`timeout`](Self::timeout) alone. Off by default.
    ///
    /// Once set, the attempt ignores the read/write budget, including one this request
    /// names through [`read_write_timeout`](Self::read_write_timeout): an upload that
    /// stops handing over chunks, a head that stops arriving and a body whose chunks stop
    /// arriving are all cut by `timeout` instead. `timeout` still bounds a single attempt,
    /// falls back to the client configuration when unset, and reaches the reading of a
    /// streamed response body. Connection setup, the streamed-body flags and the retry
    /// loop are untouched.
    pub timeout_only: bool,
}

impl OperationOptions {
    /// Sets the maximum number of attempts for this request, the first one included.
    pub fn with_retry_max_attempts(mut self, value: u32) -> Self {
        self.retry_max_attempts = Some(value);
        self
    }

    /// Sets the read/write timeout applied to a single request attempt.
    pub fn with_read_write_timeout(mut self, value: Duration) -> Self {
        self.read_write_timeout = Some(value);
        self
    }

    /// Sets the absolute span applied to a single request attempt.
    pub fn with_timeout(mut self, value: Duration) -> Self {
        self.timeout = Some(value);
        self
    }

    /// Bounds a single request attempt by its `timeout` alone, ignoring the read/write
    /// budget of the attempt.
    pub fn with_timeout_only(mut self, value: bool) -> Self {
        self.timeout_only = value;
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
        assert!(opts.timeout.is_none());
        assert!(!opts.timeout_only);
    }

    #[test]
    fn test_operation_options_builders() {
        let opts = OperationOptions::default()
            .with_retry_max_attempts(5)
            .with_read_write_timeout(Duration::from_secs(10))
            .with_timeout(Duration::from_secs(60))
            .with_timeout_only(true);
        assert_eq!(opts.retry_max_attempts, Some(5));
        assert_eq!(opts.read_write_timeout, Some(Duration::from_secs(10)));
        assert_eq!(opts.timeout, Some(Duration::from_secs(60)));
        assert!(opts.timeout_only);
    }
}
