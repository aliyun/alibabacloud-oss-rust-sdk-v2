use std::sync::Arc;

use async_trait::async_trait;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::transport::{RequestMessage, ResponseMessage};

/// Runs the response handlers registered in the execute context after the
/// inner middleware returns a response.
pub struct ResponseCheckerExecuteMiddleware {
    next: Arc<dyn ExecuteMiddleware>,
}

impl ResponseCheckerExecuteMiddleware {
    pub fn new(next: Arc<dyn ExecuteMiddleware>) -> Self {
        Self { next }
    }
}

#[async_trait]
impl ExecuteMiddleware for ResponseCheckerExecuteMiddleware {
    async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut response = self.next.execute(request, context).await?;
        for handler in &context.on_response_message {
            handler(&mut response)?;
        }
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use http::{Method, StatusCode};
    use url::Url;

    use super::*;
    use crate::transport::ResponseBody;

    struct OkMiddleware;

    #[async_trait]
    impl ExecuteMiddleware for OkMiddleware {
        async fn execute(
            &self,
            request: &mut RequestMessage,
            _context: &mut ExecuteContext,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            Ok(ResponseMessage {
                status: StatusCode::OK,
                headers: Default::default(),
                body: ResponseBody::Buffered(bytes::Bytes::new()),
                request_target: request.request_target(),
            })
        }
    }

    #[tokio::test]
    async fn test_handlers_run_in_order() {
        let order = Arc::new(Mutex::new(Vec::new()));
        let middleware = ResponseCheckerExecuteMiddleware::new(Arc::new(OkMiddleware));

        let mut context = ExecuteContext::default();
        let order_a = order.clone();
        context.on_response_message.push(Arc::new(move |_| {
            order_a.lock().unwrap().push("a");
            Ok(())
        }));
        let order_b = order.clone();
        context.on_response_message.push(Arc::new(move |_| {
            order_b.lock().unwrap().push("b");
            Ok(())
        }));

        let mut request =
            RequestMessage::new(Method::GET, Url::parse("https://example.com").unwrap());
        middleware
            .execute(&mut request, &mut context)
            .await
            .unwrap();
        assert_eq!(*order.lock().unwrap(), vec!["a", "b"]);
    }

    #[tokio::test]
    async fn test_handler_error_propagates() {
        let middleware = ResponseCheckerExecuteMiddleware::new(Arc::new(OkMiddleware));

        let mut context = ExecuteContext::default();
        context
            .on_response_message
            .push(Arc::new(|_| Err("service error".into())));
        let reached = Arc::new(Mutex::new(false));
        let reached_clone = reached.clone();
        context.on_response_message.push(Arc::new(move |_| {
            *reached_clone.lock().unwrap() = true;
            Ok(())
        }));

        let mut request =
            RequestMessage::new(Method::GET, Url::parse("https://example.com").unwrap());
        let result = middleware.execute(&mut request, &mut context).await;
        assert!(result.is_err());
        // Handlers after the failing one must not run.
        assert!(!*reached.lock().unwrap());
    }
}
