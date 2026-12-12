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

/// The [`crate::OperationInput`] metadata key carrying the per-operation
/// handlers as an `Arc<Vec<ResponseHandler>>`, appended after the engine's own.
pub const OPM_RESPONSE_HANDLER: &str = "opm-response-handler";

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

/// Appends `handler` to the list the executor mounts from
/// [`OPM_RESPONSE_HANDLER`].
pub(crate) fn add_response_handler(input: &mut crate::OperationInput, handler: ResponseHandler) {
    let mut handlers = input
        .op_metadata
        .get(OPM_RESPONSE_HANDLER)
        .and_then(|value| value.downcast_ref::<Vec<ResponseHandler>>())
        .cloned()
        .unwrap_or_default();
    handlers.push(handler);
    input
        .op_metadata
        .set(OPM_RESPONSE_HANDLER, Arc::new(handlers));
}

/// Compares the CRC64 computed from the bytes sent with the one the service
/// states in `x-oss-hash-crc64ecma`. A value of none is accepted, since an
/// unsigned response cannot be checked.
///
/// Shared by the upload handlers, which fail the attempt inside the retry loop,
/// and by [`crate::Client::append_object_with_options`], which compares after the
/// result is built so a mismatch never appends twice.
pub(crate) fn check_crc64(
    client: u64,
    server: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if server.is_empty() {
        return Ok(());
    }
    let client = client.to_string();
    if client == server {
        return Ok(());
    }
    let message = format!("crc is inconsistent, client {client}, server {server}");
    Err(crate::ClientError::new("CRCInconsistent", &message).into())
}

/// Fails the operation when the response states a `x-oss-hash-crc64ecma` that
/// the bytes sent do not add up to. A response that states none is accepted.
pub(crate) fn crc64_response_checker(observer: Arc<crate::Crc64Observer>) -> ResponseHandler {
    sync_response_handler(move |response| {
        check_crc64(
            observer.crc(),
            response.header("x-oss-hash-crc64ecma").unwrap_or(""),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BodyStream;
    use crate::StreamObserver;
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

    fn response_with_crc(value: Option<&str>) -> ResponseMessage {
        let mut headers = HeaderMap::new();
        if let Some(value) = value {
            headers.insert(
                "x-oss-hash-crc64ecma",
                HeaderValue::from_str(value).unwrap(),
            );
        }
        ResponseMessage {
            status: StatusCode::OK,
            headers,
            body: ResponseBody::Buffered(Bytes::new()),
            request_target: String::new(),
        }
    }

    #[test]
    fn add_response_handler_appends_to_the_mounted_list() {
        let mut input = crate::OperationInput::default();
        let handler = sync_response_handler(|_| Ok(()));
        add_response_handler(&mut input, handler.clone());
        add_response_handler(&mut input, handler);

        // The executor reads the key back as exactly this type.
        let mounted = input
            .op_metadata
            .get(OPM_RESPONSE_HANDLER)
            .and_then(|value| value.downcast_ref::<Vec<ResponseHandler>>())
            .unwrap();
        assert_eq!(mounted.len(), 2);
    }

    #[tokio::test]
    async fn crc64_checker_accepts_a_response_that_states_no_crc() {
        let observer = Arc::new(crate::Crc64Observer::new(0));
        observer.on_data(b"hello");
        let checker = crc64_response_checker(observer);

        checker(&mut response_with_crc(None)).await.unwrap();
        checker(&mut response_with_crc(Some(""))).await.unwrap();
    }

    #[tokio::test]
    async fn crc64_checker_compares_the_stated_crc() {
        let observer = Arc::new(crate::Crc64Observer::new(0));
        observer.on_data(b"hello");
        let client = crate::utils::calc_crc64(0, b"hello").to_string();
        let checker = crc64_response_checker(observer);

        checker(&mut response_with_crc(Some(&client)))
            .await
            .unwrap();

        let err = checker(&mut response_with_crc(Some("1")))
            .await
            .unwrap_err();
        let error = err.downcast_ref::<crate::ClientError>().unwrap();
        assert_eq!(error.code(), "CRCInconsistent");
        assert_eq!(
            error.message(),
            format!("crc is inconsistent, client {client}, server 1")
        );
    }
}
