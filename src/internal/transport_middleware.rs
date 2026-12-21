use std::sync::Arc;

use async_trait::async_trait;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::transport::{HttpTransport, RequestMessage, RequestOptions, ResponseMessage};

/// Sends the request through the configured [`HttpTransport`] — the terminal
/// middleware of the executor stack.
pub struct TransportExecuteMiddleware {
    transport: Arc<dyn HttpTransport>,
}

impl TransportExecuteMiddleware {
    pub fn new(transport: Arc<dyn HttpTransport>) -> Self {
        Self { transport }
    }
}

#[async_trait]
impl ExecuteMiddleware for TransportExecuteMiddleware {
    async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let options = RequestOptions {
            read_write_timeout: context.read_write_timeout,
            timeout: context.timeout,
            stream_response: context.stream_response,
            stream_request: context.stream_request,
        };
        self.transport.send(request, &options).await
    }
}
