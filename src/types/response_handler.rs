use std::sync::Arc;

use crate::transport::ResponseMessage;

/// A response handler invoked by the response-checker middleware.
///
/// Handlers run in order after the response is received; the service-error
/// handler is always first so that error responses are converted into
/// `ServiceError` before user handlers run.
///
/// This is a public mounting point, carried on `ClientOptions`.
pub type ResponseHandler = Arc<
    dyn Fn(&mut ResponseMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;
