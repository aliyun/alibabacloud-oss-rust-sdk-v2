use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::utils::{is_valid_bucket_name, is_valid_method, is_valid_object_name};
use crate::{AuthMethod, ByteContent, ClientError, Headers};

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
            status: self.status,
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
