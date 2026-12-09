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
            handler(&mut response).await?;
        }
        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use http::{Method, StatusCode};

    use super::*;
    use crate::BodyStream;
    use crate::transport::ResponseBody;
    use crate::{ResponseHandlerFuture, sync_response_handler};

    type BoxError = Box<dyn std::error::Error + Send + Sync>;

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

    struct StreamMiddleware;

    #[async_trait]
    impl ExecuteMiddleware for StreamMiddleware {
        async fn execute(
            &self,
            request: &mut RequestMessage,
            _context: &mut ExecuteContext,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            let stream: BodyStream =
                BodyStream::new(futures_util::stream::iter(vec![Ok::<_, BoxError>(
                    bytes::Bytes::from_static(b"hello"),
                )]));
            Ok(ResponseMessage {
                status: StatusCode::OK,
                headers: Default::default(),
                body: ResponseBody::Stream(stream),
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
        context
            .on_response_message
            .push(sync_response_handler(move |_| {
                order_a.lock().unwrap().push("a");
                Ok(())
            }));
        let order_b = order.clone();
        context
            .on_response_message
            .push(sync_response_handler(move |_| {
                order_b.lock().unwrap().push("b");
                Ok(())
            }));

        let mut request = RequestMessage::new(Method::GET, "https://example.com".to_string());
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
            .push(sync_response_handler(|_| Err("service error".into())));
        let reached = Arc::new(Mutex::new(false));
        let reached_clone = reached.clone();
        context
            .on_response_message
            .push(sync_response_handler(move |_| {
                *reached_clone.lock().unwrap() = true;
                Ok(())
            }));

        let mut request = RequestMessage::new(Method::GET, "https://example.com".to_string());
        let result = middleware.execute(&mut request, &mut context).await;
        assert!(result.is_err());
        // Handlers after the failing one must not run.
        assert!(!*reached.lock().unwrap());
    }

    /// A handler may await the streamed body, which leaves it buffered for the
    /// models.
    #[tokio::test]
    async fn test_handler_drains_streamed_body() {
        let middleware = ResponseCheckerExecuteMiddleware::new(Arc::new(StreamMiddleware));

        let mut context = ExecuteContext::default();
        context
            .on_response_message
            .push(Arc::new(|response| -> ResponseHandlerFuture<'_> {
                Box::pin(async move {
                    response.body_bytes().await?;
                    Ok(())
                })
            }));

        let mut request = RequestMessage::new(Method::GET, "https://example.com".to_string());
        let response = middleware
            .execute(&mut request, &mut context)
            .await
            .unwrap();
        match response.body {
            ResponseBody::Buffered(bytes) => {
                assert_eq!(bytes, bytes::Bytes::from_static(b"hello"))
            }
            ResponseBody::Stream(_) => panic!("the handler buffered the body"),
        }
    }
}
