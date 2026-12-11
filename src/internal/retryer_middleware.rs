use std::sync::Arc;

use async_trait::async_trait;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::retry::Retryer;
use crate::transport::{RequestMessage, ResponseMessage};
use crate::utils::sleep_with_context;

/// Retries failed attempts according to the configured retryer.
///
/// A retry happens only when attempts remain, the request body is replayable,
/// and the error is retryable. Before each retry the signing time is restored to
/// its original value, and a measured clock offset takes over signing.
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
                    if request.body.as_ref().is_some_and(|body| body.is_one_shot()) {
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

                    // Signing takes over a clock offset measured by an earlier attempt.
                    if let Some(offset) = context.clock_offset.as_ref().and_then(|slot| slot.get())
                    {
                        context.signing_context.clock_offset = offset;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    use http::{Method, StatusCode};

    use super::*;
    use crate::ByteStream;
    use crate::RequestBody;
    use crate::retry::Standard;
    use crate::transport::ResponseBody;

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

    /// Reports a service error that states its own retryability.
    struct MarkingMiddleware {
        failures_before_success: u32,
        calls: AtomicU32,
    }

    #[async_trait]
    impl ExecuteMiddleware for MarkingMiddleware {
        async fn execute(
            &self,
            request: &mut RequestMessage,
            _context: &mut ExecuteContext,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            let calls = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            if calls <= self.failures_before_success {
                let mut service_error = crate::ServiceError::new(
                    403,
                    request.request_target(),
                    HashMap::from([("Code".to_string(), "NoSuchKey".to_string())]),
                    crate::Headers::new(),
                    bytes::Bytes::new(),
                );
                service_error.retryable = Some(true);
                return Err(Box::new(service_error));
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
                .is_some_and(|e| e.kind() == io::ErrorKind::ConnectionReset)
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
        RequestMessage::new(Method::GET, "https://example.com".to_string())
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

    /// A service error that states it is retryable is retried.
    #[tokio::test]
    async fn test_retry_for_a_stated_retryability() {
        let marking = Arc::new(MarkingMiddleware {
            failures_before_success: 1,
            calls: AtomicU32::new(0),
        });
        let middleware =
            RetryerExecuteMiddleware::new(marking.clone(), Arc::new(Standard::default()));

        let mut context = ExecuteContext {
            retry_max_attempts: 3,
            ..Default::default()
        };
        let response = middleware
            .execute(&mut request(), &mut context)
            .await
            .unwrap();

        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(marking.calls.load(Ordering::SeqCst), 2);
    }

    /// Records the signing clock offset of every attempt, measures one before
    /// failing the first attempt and succeeds afterwards.
    struct RecordingMiddleware {
        measured: Option<i64>,
        calls: AtomicU32,
        seen: std::sync::Mutex<Vec<i64>>,
    }

    #[async_trait]
    impl ExecuteMiddleware for RecordingMiddleware {
        async fn execute(
            &self,
            request: &mut RequestMessage,
            context: &mut ExecuteContext,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            let calls = self.calls.fetch_add(1, Ordering::SeqCst) + 1;
            self.seen
                .lock()
                .unwrap()
                .push(context.signing_context.clock_offset);
            if calls == 1 {
                if let (Some(offset), Some(slot)) = (self.measured, &context.clock_offset) {
                    slot.set(offset);
                }
                return Err(Box::new(io::Error::new(
                    io::ErrorKind::ConnectionReset,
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

    fn recording_context(offset: i64) -> ExecuteContext {
        ExecuteContext {
            retry_max_attempts: 3,
            clock_offset: Some(Arc::new(crate::internal::MeasuredClockOffset::new())),
            signing_context: crate::signer::SigningContext {
                clock_offset: offset,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// A measured clock offset takes over signing on the next attempt.
    #[tokio::test]
    async fn test_retry_applies_a_measured_clock_offset() {
        let recording = Arc::new(RecordingMiddleware {
            measured: Some(3600),
            calls: AtomicU32::new(0),
            seen: std::sync::Mutex::new(Vec::new()),
        });
        let middleware = RetryerExecuteMiddleware::new(
            recording.clone(),
            Arc::new(TestRetryer { max_attempts: 3 }),
        );

        let mut context = recording_context(0);
        middleware
            .execute(&mut request(), &mut context)
            .await
            .unwrap();

        assert_eq!(*recording.seen.lock().unwrap(), vec![0, 3600]);
    }

    /// An operation that measured nothing leaves the signing offset alone.
    #[tokio::test]
    async fn test_retry_keeps_the_signing_offset_of_an_unmeasured_operation() {
        let recording = Arc::new(RecordingMiddleware {
            measured: None,
            calls: AtomicU32::new(0),
            seen: std::sync::Mutex::new(Vec::new()),
        });
        let middleware = RetryerExecuteMiddleware::new(
            recording.clone(),
            Arc::new(TestRetryer { max_attempts: 3 }),
        );

        let mut context = recording_context(3600);
        middleware
            .execute(&mut request(), &mut context)
            .await
            .unwrap();

        assert_eq!(*recording.seen.lock().unwrap(), vec![3600, 3600]);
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
        request.body = Some(RequestBody::from_stream(
            ByteStream::new(futures_util::stream::empty()),
            Some(0),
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
