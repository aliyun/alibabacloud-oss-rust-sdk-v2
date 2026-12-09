use std::fmt;
use std::sync::Arc;

use bytes::Bytes;
use http::{HeaderMap, Method, StatusCode};

use crate::{BodyStream, ByteContent};

/// The largest body length reserved up front when draining a streamed body.
const RESERVE_LIMIT: usize = 8 * 1024 * 1024;

/// The HTTP request message passed through the executor stack.
///
/// Headers use [`http::HeaderMap`]: names are case-insensitive and the map is
/// accepted directly by the transport.
pub struct RequestMessage {
    pub method: Method,
    /// The full request URL, scheme included, with the key already escaped and
    /// the query appended. The transport parses it at the network boundary.
    pub uri: String,
    pub headers: HeaderMap,
    pub body: Option<Arc<dyn ByteContent>>,
}

impl RequestMessage {
    pub fn new(method: Method, uri: String) -> Self {
        Self {
            method,
            uri,
            headers: HeaderMap::new(),
            body: None,
        }
    }

    /// Inserts a header. `HeaderMap` validates and lowercases the name; returns
    /// an error if the name or value is not a valid HTTP header.
    pub fn insert_header(
        &mut self,
        name: &str,
        value: impl Into<String>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let name = http::HeaderName::from_bytes(name.as_bytes())?;
        let value = http::HeaderValue::from_str(&value.into())?;
        self.headers.insert(name, value);
        Ok(())
    }

    /// Gets a header value by name (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// Returns true if the request body can be sent more than once,
    /// which is required for retrying the request.
    pub fn is_body_replayable(&self) -> bool {
        self.body.as_ref().is_none_or(|b| !b.is_one_shot())
    }

    /// The request target used for error reporting, e.g. `GET https://...`.
    pub fn request_target(&self) -> String {
        format!("{} {}", self.method, self.uri)
    }
}

impl fmt::Debug for RequestMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RequestMessage")
            .field("method", &self.method)
            .field("uri", &self.uri)
            .field("headers", &self.headers)
            .field("body", &self.body.as_ref().map(|b| b.content_length()))
            .finish()
    }
}

/// The response body, either streamed or buffered in memory.
///
/// Error responses (non-2xx) and 203 responses are buffered by the transport
/// middleware.
pub enum ResponseBody {
    Stream(BodyStream),
    Buffered(Bytes),
}

/// The HTTP response message returned by the executor stack.
pub struct ResponseMessage {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: ResponseBody,
    /// The request target for error reporting, e.g. `GET https://...`.
    pub request_target: String,
}

impl ResponseMessage {
    pub fn is_success(&self) -> bool {
        self.status.is_success()
    }

    /// Gets a response header value by name (case-insensitive).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }

    /// Returns the buffered body bytes, reading the stream into memory if
    /// necessary. The buffered content is kept for subsequent calls. A read
    /// error discards the unread remainder.
    pub async fn body_bytes(&mut self) -> Result<Bytes, Box<dyn std::error::Error + Send + Sync>> {
        if matches!(self.body, ResponseBody::Stream(_)) {
            let stream =
                match std::mem::replace(&mut self.body, ResponseBody::Buffered(Bytes::new())) {
                    ResponseBody::Stream(stream) => stream,
                    ResponseBody::Buffered(_) => unreachable!(),
                };
            // The stated length sizes the buffer once, up to the reserve limit.
            let reserve = self
                .header("content-length")
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(0)
                .min(RESERVE_LIMIT);
            let bytes = stream.drain(reserve).await?;
            self.body = ResponseBody::Buffered(bytes.clone());
        }
        match &self.body {
            ResponseBody::Buffered(bytes) => Ok(bytes.clone()),
            ResponseBody::Stream(_) => unreachable!(),
        }
    }

    /// Converts the body into a stream for streaming consumption.
    pub fn into_body_stream(&mut self) -> Option<BodyStream> {
        match std::mem::replace(&mut self.body, ResponseBody::Buffered(Bytes::new())) {
            ResponseBody::Stream(stream) => Some(stream),
            ResponseBody::Buffered(bytes) => {
                if bytes.is_empty() {
                    None
                } else {
                    Some(BodyStream::new(futures_util::stream::once(async {
                        Ok(bytes)
                    })))
                }
            }
        }
    }
}

impl fmt::Debug for ResponseMessage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResponseMessage")
            .field("status", &self.status)
            .field("headers", &self.headers)
            .field("body", &"<body>")
            .field("request_target", &self.request_target)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_message_headers_case_insensitive() {
        let mut request = RequestMessage::new(
            Method::GET,
            "https://bucket.oss-cn-hangzhou.aliyuncs.com/key".to_string(),
        );
        request.insert_header("Content-Type", "text/plain").unwrap();
        request.insert_header("X-Oss-Meta-Author", "alice").unwrap();

        assert_eq!(request.header("content-type"), Some("text/plain"));
        assert_eq!(request.header("CONTENT-TYPE"), Some("text/plain"));
        assert_eq!(request.header("x-oss-meta-author"), Some("alice"));
        assert_eq!(request.header("x-oss-not-exist"), None);
        assert!(request.headers.contains_key("content-type"));
    }

    #[test]
    fn test_request_message_body_replayable() {
        let mut request = RequestMessage::new(
            Method::PUT,
            "https://bucket.oss-cn-hangzhou.aliyuncs.com/key".to_string(),
        );
        // No body is replayable.
        assert!(request.is_body_replayable());

        request.body = Some(crate::RequestBody::from_string("hello"));
        assert!(request.is_body_replayable());

        request.body = Some(crate::RequestBody::from_bytes(Bytes::from("hello")));
        assert!(request.is_body_replayable());

        // One-shot streams are not replayable.
        let stream = crate::ByteStream::new(futures_util::stream::empty());
        request.body = Some(crate::RequestBody::from_stream(stream, None));
        assert!(!request.is_body_replayable());
    }

    #[test]
    fn test_request_message_request_target() {
        let request = RequestMessage::new(
            Method::GET,
            "https://bucket.oss-cn-hangzhou.aliyuncs.com/key".to_string(),
        );
        assert_eq!(
            request.request_target(),
            "GET https://bucket.oss-cn-hangzhou.aliyuncs.com/key"
        );
    }

    #[tokio::test]
    async fn test_response_message_body_bytes_from_stream() {
        let stream =
            futures_util::stream::iter(vec![Ok(Bytes::from("hello ")), Ok(Bytes::from("world"))]);
        let mut response = ResponseMessage {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: ResponseBody::Stream(BodyStream::new(stream)),
            request_target: "GET https://example.com".to_string(),
        };

        assert_eq!(
            response.body_bytes().await.unwrap(),
            Bytes::from("hello world")
        );
        // Second call returns the buffered content.
        assert_eq!(
            response.body_bytes().await.unwrap(),
            Bytes::from("hello world")
        );
    }

    /// A stream that reports being dropped, standing in for the transport
    /// behind a body.
    struct ReadOnce(Arc<std::sync::atomic::AtomicBool>);

    impl futures_util::Stream for ReadOnce {
        type Item = Result<Bytes, Box<dyn std::error::Error + Send + Sync>>;

        fn poll_next(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<Option<Self::Item>> {
            std::task::Poll::Ready(Some(Err("broken pipe".into())))
        }
    }

    impl Drop for ReadOnce {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }

    #[tokio::test]
    async fn test_response_message_body_bytes_releases_a_failed_stream() {
        use std::sync::atomic::{AtomicBool, Ordering};

        let dropped = Arc::new(AtomicBool::new(false));
        let mut response = ResponseMessage {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: ResponseBody::Stream(BodyStream::new(ReadOnce(dropped.clone()))),
            request_target: "GET https://example.com".to_string(),
        };

        let err = response.body_bytes().await.unwrap_err();
        assert_eq!(err.to_string(), "broken pipe");
        assert!(dropped.load(Ordering::SeqCst));
        match &response.body {
            ResponseBody::Buffered(bytes) => assert!(bytes.is_empty()),
            ResponseBody::Stream(_) => panic!("the failed stream was kept"),
        }
    }

    #[tokio::test]
    async fn test_response_message_into_body_stream() {
        use futures_util::StreamExt;

        let mut response = ResponseMessage {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: ResponseBody::Buffered(Bytes::from("hello")),
            request_target: "GET https://example.com".to_string(),
        };
        let mut stream = response.into_body_stream().unwrap();
        assert_eq!(stream.next().await.unwrap().unwrap(), Bytes::from("hello"));
        assert!(stream.next().await.is_none());

        let mut empty = ResponseMessage {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: ResponseBody::Buffered(Bytes::new()),
            request_target: "GET https://example.com".to_string(),
        };
        assert!(empty.into_body_stream().is_none());
    }

    #[test]
    fn test_response_message_header_case_insensitive() {
        let mut headers = HeaderMap::new();
        headers.insert("x-oss-request-id", http::HeaderValue::from_static("req-id"));
        let response = ResponseMessage {
            status: StatusCode::OK,
            headers,
            body: ResponseBody::Buffered(Bytes::new()),
            request_target: String::new(),
        };
        assert_eq!(response.header("x-oss-request-id"), Some("req-id"));
        assert_eq!(response.header("X-OSS-REQUEST-ID"), Some("req-id"));
    }
}
