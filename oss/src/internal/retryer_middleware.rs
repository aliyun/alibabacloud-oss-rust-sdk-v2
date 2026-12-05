use std::sync::Arc;

use async_trait::async_trait;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::retry::Retryer;
use crate::transport::{RequestMessage, ResponseMessage};
use crate::utils::sleep_with_context;

/// Retries failed attempts according to the configured retryer.
///
/// A retry happens only when attempts remain, the request body is replayable,
/// and the error is retryable. The signing time is restored to its original
/// value before each retry.
pub struct RetryerExecuteMiddleware {
    next: Arc<dyn ExecuteMiddleware>,
    retryer: Arc<dyn Retryer>,
}

impl RetryerExecuteMiddleware {
    pub fn new(next: Arc<dyn ExecuteMiddleware>, retryer: Arc<dyn Retryer>) -> Self {
        Self { next, retryer }
    }
}

#[async_trait]
impl ExecuteMiddleware for RetryerExecuteMiddleware {
    async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let max_attempts = context.retry_max_attempts.max(1);
        let sign_time = context.signing_context.time;
        let mut attempt = 0u32;

        loop {
            match self.next.execute(request, context).await {
                Ok(response) => return Ok(response),
                Err(err) => {
                    attempt += 1;
                    if attempt >= max_attempts {
                        return Err(err);
                    }
                    // One-shot bodies are not retried; replayability is read
                    // from the request body itself.
                    if request
                        .body
                        .as_ref()
                        .map_or(false, |body| !body.is_replayable())
                    {
                        return Err(err);
                    }
                    if !self.retryer.is_error_retryable(err.as_ref()) {
                        return Err(err);
                    }
                    let delay = match self.retryer.retry_delay(attempt, err.as_ref()) {
                        Ok(delay) => delay,
                        Err(_) => return Err(err),
                    };

                    sleep_with_context(delay).await;

                    // Reset the signing time to the original time base.
                    context.signing_context.time = sign_time;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    use http::{Method, StatusCode};
    use url::Url;

    use super::*;
    use crate::client::ByteStream;
    use crate::transport::ResponseBody;
    use crate::BodyContent;

    struct FlakyMiddleware {
        failures_before_success: u32,
        calls: AtomicU32,
        error_kind: io::ErrorKind,
    }

    #[async_trait]
    impl ExecuteMiddleware for FlakyMiddleware {
        async fn execute(
            &self,
            request: &mut RequestMessage,
            _context: &mut ExecuteContext,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            let calls = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            if calls <= self.failures_before_success {
                return Err(Box::new(io::Error::new(
                    self.error_kind,
                    "connection reset by peer",
                )));
            }
            Ok(ResponseMessage {
                status: StatusCode::OK,
                headers: Default::default(),
                body: ResponseBody::Buffered(bytes::Bytes::new()),
                request_target: request.request_target(),
            })
        }
    }

    struct TestRetryer {
        max_attempts: u32,
    }

    impl Retryer for TestRetryer {
        fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
            err.downcast_ref::<io::Error>()
                .map_or(false, |e| e.kind() == io::ErrorKind::ConnectionReset)
        }

        fn max_attempts(&self) -> u32 {
            self.max_attempts
        }

        fn retry_delay(
            &self,
            _attempt: u32,
            _err: &(dyn std::error::Error + 'static),
        ) -> Result<Duration, Box<dyn std::error::Error + Send + Sync>> {
            Ok(Duration::from_millis(1))
        }
    }

    fn request() -> RequestMessage {
        RequestMessage::new(Method::GET, Url::parse("https://example.com").unwrap())
    }

    #[tokio::test]
    async fn test_retry_until_success() {
        let flaky = Arc::new(FlakyMiddleware {
            failures_before_success: 2,
            calls: AtomicU32::new(0),
            error_kind: io::ErrorKind::ConnectionReset,
        });
        let middleware =
            RetryerExecuteMiddleware::new(flaky.clone(), Arc::new(TestRetryer { max_attempts: 3 }));

        let mut context = ExecuteContext {
            retry_max_attempts: 3,
            ..Default::default()
        };
        let response = middleware
            .execute(&mut request(), &mut context)
            .await
            .unwrap();
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(flaky.calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn test_retry_exhausted() {
        let flaky = Arc::new(FlakyMiddleware {
            failures_before_success: 10,
            calls: AtomicU32::new(0),
            error_kind: io::ErrorKind::ConnectionReset,
        });
        let middleware =
            RetryerExecuteMiddleware::new(flaky.clone(), Arc::new(TestRetryer { max_attempts: 3 }));

        let mut context = ExecuteContext {
            retry_max_attempts: 3,
            ..Default::default()
        };
        let result = middleware.execute(&mut request(), &mut context).await;
        assert!(result.is_err());
        assert_eq!(flaky.calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn test_no_retry_for_non_retryable_error() {
        let flaky = Arc::new(FlakyMiddleware {
            failures_before_success: 10,
            calls: AtomicU32::new(0),
            error_kind: io::ErrorKind::PermissionDenied,
        });
        let middleware =
            RetryerExecuteMiddleware::new(flaky.clone(), Arc::new(TestRetryer { max_attempts: 3 }));

        let mut context = ExecuteContext {
            retry_max_attempts: 3,
            ..Default::default()
        };
        let result = middleware.execute(&mut request(), &mut context).await;
        assert!(result.is_err());
        assert_eq!(flaky.calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn test_no_retry_for_non_replayable_body() {
        let flaky = Arc::new(FlakyMiddleware {
            failures_before_success: 10,
            calls: AtomicU32::new(0),
            error_kind: io::ErrorKind::ConnectionReset,
        });
        let middleware =
            RetryerExecuteMiddleware::new(flaky.clone(), Arc::new(TestRetryer { max_attempts: 3 }));

        // A stream body is one-shot: the retryer reads it from the request.
        let mut request = request();
        request.body = Some(BodyContent::from_stream(
            ByteStream::new(futures_util::stream::empty()),
            0,
            None,
        ));
        let mut context = ExecuteContext {
            retry_max_attempts: 3,
            ..Default::default()
        };
        let result = middleware.execute(&mut request, &mut context).await;
        assert!(result.is_err());
        assert_eq!(flaky.calls.load(Ordering::SeqCst), 1);
    }
}
