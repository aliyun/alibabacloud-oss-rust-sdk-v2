use std::sync::Arc;
use std::time::Duration;

use crate::signer::SigningContext;
use crate::transport::ResponseMessage;
use crate::FeatureFlags;

/// A response handler invoked by the response-checker middleware.
///
/// Handlers run in order after the response is received; the service-error
/// handler is always first so that error responses are converted into
/// `ServiceError` before user handlers run.
pub type ResponseHandler = Arc<
    dyn Fn(&mut ResponseMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;

/// Per-operation execution state shared by all middlewares in the stack.
pub struct ExecuteContext {
    /// Maximum number of attempts (including the first attempt).
    pub retry_max_attempts: u32,
    /// Timeout applied to a single request attempt.
    pub request_once_timeout: Option<Duration>,
    /// Signing inputs and outputs for the current attempt.
    pub signing_context: SigningContext,
    /// Response handlers, service-error handler first.
    pub on_response_message: Vec<ResponseHandler>,
    /// Client feature flags (e.g. CRC64 checks).
    pub feature_flags: FeatureFlags,
    /// Whether the request body can be replayed for retries.
    pub request_body_replayable: bool,
}

impl Default for ExecuteContext {
    fn default() -> Self {
        Self {
            retry_max_attempts: 1,
            request_once_timeout: None,
            signing_context: SigningContext::default(),
            on_response_message: Vec::new(),
            feature_flags: FeatureFlags::DEFAULT,
            request_body_replayable: true,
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
        assert!(context.request_once_timeout.is_none());
        assert!(context.on_response_message.is_empty());
        assert!(context.request_body_replayable);
        assert!(context.signing_context.credentials.is_none());
    }
}
