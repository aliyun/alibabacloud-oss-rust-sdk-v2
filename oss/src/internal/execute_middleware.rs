use async_trait::async_trait;

use super::ExecuteContext;
use crate::transport::{RequestMessage, ResponseMessage};

/// A middleware in the executor stack.
///
/// Implementations process the request, delegate to the next middleware, and
/// may inspect or transform the response (or error) on the way back.
// `async_trait` adds `#[must_use]` to a future that is already `#[must_use]`.
#[allow(clippy::double_must_use)]
#[async_trait]
pub trait ExecuteMiddleware: Send + Sync {
    async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>>;
}
