use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use crate::transport::{ResponseBody, ResponseMessage};

/// The future a [`ResponseHandler`] returns, borrowing the response while it
/// drains it.
pub type ResponseHandlerFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>> + Send + 'a>>;

/// A response handler invoked by the response-checker middleware.
///
/// Handlers run in order after the response is received; the service-error
/// handler is always first so that error responses are converted into
/// `ServiceError` before user handlers run. Handlers run inside the retry loop,
/// so a failure raised while reading the body is classified by the retryer
/// instead of surfacing to the caller mid-read.
///
/// This is a public mounting point, carried on `ClientOptions`.
pub type ResponseHandler =
    Arc<dyn Fn(&mut ResponseMessage) -> ResponseHandlerFuture<'_> + Send + Sync>;

/// The [`crate::OperationInput`] metadata key that asks the transport to hand
/// the response body out as a stream instead of reading it here. The SDK sets
/// it for operations whose result hands the body to the caller, such as
/// GetObject.
pub const OPM_STREAM_RESPONSE: &str = "opm-stream-response";

/// A [`ResponseHandler`] that reads a streamed body into memory before the
/// response leaves the executor stack.
///
/// Mount it on an operation marked with [`OPM_STREAM_RESPONSE`]; the transport
/// completes every other body. A body that ends before its stated length fails
/// as an `UnexpectedEof` io error, which the retryer classifies as retryable.
///
/// A body the transport already completed is left alone: only a stream can be
/// truncated mid-read. Whether a response carries content at all — a HEAD
/// response states an entity length while sending no body — is the transport's
/// call. A chunked stream states no length, so it is buffered but never
/// compared.
pub fn buffered_response_handler() -> ResponseHandler {
    Arc::new(|response| -> ResponseHandlerFuture<'_> {
        Box::pin(async move {
            if !matches!(response.body, ResponseBody::Stream(_)) {
                return Ok(());
            }

            let expected = response
                .header("content-length")
                .and_then(|value| value.parse::<u64>().ok());
            let bytes = response.body_bytes().await?;
            if let Some(expected) = expected {
                if bytes.len() as u64 != expected {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        format!(
                            "response body is truncated: read {} of {} bytes",
                            bytes.len(),
                            expected
                        ),
                    )
                    .into());
                }
            }
            Ok(())
        })
    })
}

/// Wraps a synchronous check as a [`ResponseHandler`], so a handler that only
/// inspects headers or an already-buffered body does not have to box a future.
///
/// ```
/// # use alibabacloud_oss_sdk_rust_v2::sync_response_handler;
/// let handler = sync_response_handler(|response| {
///     if response.is_success() {
///         Ok(())
///     } else {
///         Err("unexpected error response".into())
///     }
/// });
/// ```
pub fn sync_response_handler<F>(check: F) -> ResponseHandler
where
    F: Fn(&mut ResponseMessage) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync
        + 'static,
{
    Arc::new(move |response| {
        let result = check(response);
        Box::pin(async move { result })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BodyStream;
    use bytes::Bytes;
    use http::{HeaderMap, HeaderValue, StatusCode};

    type BoxError = Box<dyn std::error::Error + Send + Sync>;

    fn streamed(chunks: &[&str], content_length: Option<&str>) -> ResponseMessage {
        let chunks: Vec<Bytes> = chunks
            .iter()
            .map(|chunk| Bytes::from(chunk.to_string()))
            .collect();
        let stream: BodyStream = BodyStream::new(futures_util::stream::iter(
            chunks.into_iter().map(Ok::<_, BoxError>),
        ));
        let mut headers = HeaderMap::new();
        headers.insert("x-oss-request-id", HeaderValue::from_static("id-1"));
        if let Some(value) = content_length {
            headers.insert(
                http::header::CONTENT_LENGTH,
                HeaderValue::from_str(value).unwrap(),
            );
        }
        ResponseMessage {
            status: StatusCode::OK,
            headers,
            body: ResponseBody::Stream(stream),
            request_target: "GET https://example.com".to_string(),
        }
    }

    #[tokio::test]
    async fn buffered_handler_keeps_the_body_in_memory() {
        let handler = buffered_response_handler();
        let mut response = streamed(&["hello ", "world"], None);
        handler(&mut response).await.unwrap();

        match &response.body {
            ResponseBody::Buffered(bytes) => assert_eq!(bytes, &Bytes::from("hello world")),
            ResponseBody::Stream(_) => panic!("the body was not buffered"),
        }
        // The body stays readable after the handler.
        assert_eq!(
            response.body_bytes().await.unwrap(),
            Bytes::from("hello world")
        );
    }

    #[tokio::test]
    async fn buffered_handler_accepts_the_stated_length() {
        let handler = buffered_response_handler();
        let mut response = streamed(&["hello"], Some("5"));
        handler(&mut response).await.unwrap();
    }

    /// The failure is an `UnexpectedEof` io error, which the retryer classifies
    /// as retryable.
    #[tokio::test]
    async fn buffered_handler_reports_a_truncated_body() {
        let handler = buffered_response_handler();
        let mut response = streamed(&["hello"], Some("10"));
        let err = handler(&mut response).await.unwrap_err();

        let io_err = err.downcast_ref::<std::io::Error>().unwrap();
        assert_eq!(io_err.kind(), std::io::ErrorKind::UnexpectedEof);
        assert!(io_err.to_string().contains("read 5 of 10 bytes"));
    }

    /// A body the transport completed stays as it is, even when it states a
    /// length the body does not match: a HEAD response carries the entity length
    /// while sending no content.
    #[tokio::test]
    async fn buffered_handler_leaves_a_completed_body_alone() {
        let mut response = ResponseMessage {
            status: StatusCode::OK,
            headers: HeaderMap::from_iter([(
                http::header::CONTENT_LENGTH,
                HeaderValue::from_static("37"),
            )]),
            body: ResponseBody::Buffered(Bytes::new()),
            request_target: String::new(),
        };

        buffered_response_handler()(&mut response).await.unwrap();
        match &response.body {
            ResponseBody::Buffered(bytes) => assert!(bytes.is_empty()),
            ResponseBody::Stream(_) => panic!("the body was replaced"),
        }
    }

    #[test]
    fn stream_response_marker_is_visible_to_the_engine() {
        let mut input = crate::OperationInput::default();
        assert!(!input.op_metadata.has(OPM_STREAM_RESPONSE));
        input.op_metadata.set(OPM_STREAM_RESPONSE, Arc::new(true));
        assert!(input.op_metadata.has(OPM_STREAM_RESPONSE));
    }
}
