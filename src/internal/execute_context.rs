use std::time::Duration;

use crate::ResponseHandler;
use crate::signer::SigningContext;

/// Per-operation execution state shared by all middlewares in the stack: the
/// retry limit, the response handlers, the signing context and the per-attempt
/// read/write timeout. Body replayability is not stored here; the retryer reads
/// it from the request body itself.
pub struct ExecuteContext {
    /// Maximum number of attempts (including the first attempt).
    pub retry_max_attempts: u32,
    /// Read/write timeout applied to a single request attempt.
    pub read_write_timeout: Option<Duration>,
    /// Signing inputs and outputs for the current attempt.
    pub signing_context: SigningContext,
    /// Response handlers, service-error handler first.
    pub on_response_message: Vec<ResponseHandler>,
    /// Whether the transport hands the response body out as a stream.
    pub stream_response: bool,
}

impl Default for ExecuteContext {
    fn default() -> Self {
        Self {
            retry_max_attempts: 1,
            read_write_timeout: None,
            signing_context: SigningContext::default(),
            on_response_message: Vec::new(),
            stream_response: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute_context_default() {
        let context = ExecuteContext::default();
        assert_eq!(context.retry_max_attempts, 1);
        assert!(context.read_write_timeout.is_none());
        assert!(context.on_response_message.is_empty());
        assert!(context.signing_context.credentials.is_none());
        assert!(!context.stream_response);
    }
}
