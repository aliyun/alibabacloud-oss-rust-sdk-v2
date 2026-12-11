//! Body streams and the read surface of a result model.
//!
//! [`ByteStream`] reads a request body, [`BodyStream`] reads a streamed response
//! body, [`ResponseBody`] is the body as the transport returned it, and
//! [`BodyDataReader`] is implemented by results that carry one.

use bytes::Bytes;
use futures_util::Stream;
use futures_util::StreamExt;
use log::error;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A body chunk read error.
pub(crate) type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// The boxed stream behind [`BodyStream`] and [`ByteStream`].
struct Chunks(Pin<Box<dyn Stream<Item = Result<Bytes, BoxError>> + Send>>);

impl Chunks {
    fn new<S>(stream: S) -> Self
    where
        S: Stream<Item = Result<Bytes, BoxError>> + Send + 'static,
    {
        Self(Box::pin(stream))
    }

    /// Discards the wrapped stream, keeping the cursor usable but empty.
    fn end(&mut self) {
        self.0 = Box::pin(futures_util::stream::empty());
    }
}

impl Stream for Chunks {
    type Item = Result<Bytes, BoxError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.0.as_mut().poll_next(cx)
    }

    /// Forwards the producer's hint.
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// The response body stream carried by operation outputs and result models.
///
/// Dropping the stream, or calling [`close`](Self::close), stops the transfer.
/// A partially read body is not reused: the connection closes instead of
/// returning to the pool.
pub struct BodyStream(Chunks);

impl BodyStream {
    pub fn new<S>(stream: S) -> Self
    where
        S: Stream<Item = Result<Bytes, BoxError>> + Send + 'static,
    {
        Self(Chunks::new(stream))
    }

    /// Stops reading the body and releases the transport.
    ///
    /// Unread chunks are discarded and later reads yield nothing. Closing a
    /// finished stream does nothing.
    ///
    /// ```
    /// use alibabacloud_oss_sdk_rust_v2::BodyStream;
    /// use bytes::Bytes;
    /// use futures_util::StreamExt;
    ///
    /// # tokio_test::block_on(async {
    /// type BoxError = Box<dyn std::error::Error + Send + Sync>;
    /// let mut body = BodyStream::new(futures_util::stream::iter(vec![
    ///     Ok::<_, BoxError>(Bytes::from_static(b"first")),
    ///     Ok(Bytes::from_static(b"second")),
    /// ]));
    /// assert_eq!(body.next().await.unwrap().unwrap(), Bytes::from_static(b"first"));
    /// body.close();
    /// assert!(body.next().await.is_none());
    /// # });
    /// ```
    pub fn close(&mut self) {
        self.0.end();
    }

    /// Reads the remaining chunks into one buffer.
    ///
    /// `reserve` sizes the buffer once, and a single-chunk body is returned
    /// without a copy. A read error discards the rest of the stream.
    pub(crate) async fn drain(mut self, reserve: usize) -> Result<Bytes, BoxError> {
        let Some(first) = self.next().await else {
            return Ok(Bytes::new());
        };
        let first = first?;
        let Some(second) = self.next().await else {
            return Ok(first);
        };
        let second = second?;

        let mut data = Vec::with_capacity(reserve.max(first.len() + second.len()));
        data.extend_from_slice(&first);
        data.extend_from_slice(&second);
        while let Some(chunk) = self.next().await {
            data.extend_from_slice(&chunk?);
        }
        Ok(Bytes::from(data))
    }
}

impl Stream for BodyStream {
    type Item = Result<Bytes, BoxError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Pin::new(&mut self.get_mut().0).poll_next(cx)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

/// The response body, either streamed or buffered in memory.
///
/// Error responses (non-2xx) and 203 responses are buffered by the transport.
pub enum ResponseBody {
    Stream(BodyStream),
    Buffered(Bytes),
}

impl Default for ResponseBody {
    fn default() -> Self {
        ResponseBody::Buffered(Bytes::new())
    }
}

impl fmt::Debug for ResponseBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResponseBody::Stream(_) => f.write_str("Stream"),
            ResponseBody::Buffered(bytes) => write!(f, "Buffered({} bytes)", bytes.len()),
        }
    }
}

impl ResponseBody {
    /// Whether the body has not been read into memory yet.
    pub fn is_stream(&self) -> bool {
        matches!(self, ResponseBody::Stream(_))
    }

    /// The body as a stream. An empty buffered body becomes `None`.
    pub fn into_body_stream(self) -> Option<BodyStream> {
        match self {
            ResponseBody::Stream(stream) => Some(stream),
            ResponseBody::Buffered(bytes) => {
                if bytes.is_empty() {
                    None
                } else {
                    Some(BodyStream::new(futures_util::stream::once(async move {
                        Ok(bytes)
                    })))
                }
            }
        }
    }

    /// The body bytes. A buffered body is handed out without a copy, and a
    /// streamed body is read to the end. A read error discards the unread
    /// remainder.
    pub async fn into_bytes(self) -> Result<Bytes, BoxError> {
        match self {
            ResponseBody::Buffered(bytes) => Ok(bytes),
            ResponseBody::Stream(stream) => stream.drain(0).await,
        }
    }

    /// The body bytes, kept for subsequent calls. `reserve` sizes the buffer of
    /// a streamed body once.
    pub(crate) async fn bytes_with_reserve(&mut self, reserve: usize) -> Result<Bytes, BoxError> {
        if self.is_stream() {
            let stream = match std::mem::replace(self, ResponseBody::Buffered(Bytes::new())) {
                ResponseBody::Stream(stream) => stream,
                ResponseBody::Buffered(_) => unreachable!(),
            };
            let bytes = stream.drain(reserve).await?;
            *self = ResponseBody::Buffered(bytes.clone());
            return Ok(bytes);
        }
        match self {
            ResponseBody::Buffered(bytes) => Ok(bytes.clone()),
            ResponseBody::Stream(_) => unreachable!(),
        }
    }

    /// Releases a streamed body, discarding its unread remainder. A buffered
    /// body is already in memory.
    pub fn close(&mut self) {
        if let ResponseBody::Stream(stream) = self {
            stream.close();
        }
    }
}

/// A boxed stream of request body chunks. `Send` but not `Sync`: poll it from
/// one task at a time.
pub struct ByteStream(Chunks);

impl Stream for ByteStream {
    type Item = Result<Bytes, BoxError>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Pin::new(&mut self.get_mut().0).poll_next(cx)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.0.size_hint()
    }
}

impl ByteStream {
    pub fn new<S>(stream: S) -> Self
    where
        S: Stream<Item = Result<Bytes, BoxError>> + Send + 'static,
    {
        Self(Chunks::new(stream))
    }
}

/// Reads data from a result that carries a body stream.
pub trait BodyDataReader {
    /// Reads all remaining data from the body stream and returns the bytes.
    fn get_all_data(&mut self) -> impl Future<Output = Result<Vec<u8>, BoxError>> + Send
    where
        Self: Send,
    {
        async move {
            match self.take_body() {
                Some(body) => match body.drain(0).await {
                    Ok(bytes) => Ok(bytes.to_vec()),
                    Err(e) => {
                        error!("Error reading body chunk: {}", e);
                        Err(e)
                    }
                },
                // No body: return empty bytes.
                None => Ok(Vec::new()),
            }
        }
    }

    /// Stops reading the body and releases the transport.
    ///
    /// Call it when leaving a read loop early: the unread remainder is
    /// discarded and later reads return nothing.
    fn close_body(&mut self) {
        if let Some(mut body) = self.take_body() {
            body.close();
        }
    }

    /// Takes the body stream, if any.
    fn take_body(&mut self) -> Option<BodyStream>;

    /// Sets the body stream.
    fn set_body(&mut self, body: Option<BodyStream>);

    /// Reads the next chunk from the body stream, keeping the stream available
    /// for subsequent calls. Returns `Ok(None)` at end of stream.
    fn try_next(&mut self) -> impl Future<Output = Result<Option<Bytes>, BoxError>> + Send
    where
        Self: Send,
    {
        async move {
            if let Some(mut body_stream) = self.take_body() {
                let result = body_stream.next().await;
                self.set_body(Some(body_stream));
                match result {
                    Some(Ok(bytes)) => Ok(Some(bytes)),
                    Some(Err(e)) => Err(e),
                    None => Ok(None),
                }
            } else {
                Ok(None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    fn streamed(chunks: &[&'static str]) -> BodyStream {
        let data: Vec<Result<Bytes, BoxError>> = chunks
            .iter()
            .map(|c| Ok(Bytes::from_static(c.as_bytes())))
            .collect();
        BodyStream::new(futures_util::stream::iter(data))
    }

    #[tokio::test]
    async fn close_stops_a_partially_read_body() {
        let mut body = streamed(&["first", "second"]);
        assert_eq!(
            body.next().await.unwrap().unwrap(),
            Bytes::from_static(b"first")
        );
        body.close();
        assert!(body.next().await.is_none());
    }

    #[tokio::test]
    async fn close_an_exhausted_body_is_a_no_op() {
        let mut body = streamed(&["only"]);
        assert!(body.next().await.is_some());
        assert!(body.next().await.is_none());
        body.close();
    }

    #[test]
    fn size_hint_forwarded() {
        assert_eq!(streamed(&["a", "b", "c"]).size_hint(), (3, Some(3)));
        assert_eq!(
            ByteStream::new(futures_util::stream::empty::<Result<Bytes, BoxError>>()).size_hint(),
            (0, Some(0))
        );
    }

    #[tokio::test]
    async fn drain_keeps_a_single_chunk_and_joins_the_rest() {
        let whole = Bytes::from_static(b"payload");
        let source = whole.clone();
        let single = BodyStream::new(futures_util::stream::once(async move {
            Ok::<_, BoxError>(source)
        }));
        let out = single.drain(0).await.unwrap();
        assert_eq!(out, whole);
        // A body delivered in one chunk is not copied.
        assert_eq!(out.as_ptr(), whole.as_ptr());

        let out = streamed(&["pay", "load"]).drain(64).await.unwrap();
        assert_eq!(out, whole);
        assert!(streamed(&[]).drain(0).await.unwrap().is_empty());
    }

    #[tokio::test]
    async fn drain_reports_the_failing_chunk() {
        let body = BodyStream::new(futures_util::stream::iter(vec![
            Ok::<_, BoxError>(Bytes::from_static(b"pay")),
            Err("broken pipe".into()),
        ]));
        let err = body.drain(0).await.unwrap_err();
        assert_eq!(err.to_string(), "broken pipe");
    }

    struct Owned(Option<BodyStream>);

    impl BodyDataReader for Owned {
        fn take_body(&mut self) -> Option<BodyStream> {
            self.0.take()
        }

        fn set_body(&mut self, body: Option<BodyStream>) {
            self.0 = body;
        }
    }

    #[tokio::test]
    async fn close_body_releases_the_result_stream() {
        let mut result = Owned(Some(streamed(&["a", "b"])));
        result.close_body();
        assert!(result.get_all_data().await.unwrap().is_empty());

        let mut result = Owned(None);
        result.close_body();
        assert_eq!(result.get_all_data().await.unwrap(), Vec::<u8>::new());
    }

    /// A stream that reports being dropped, standing in for the transport
    /// behind a body.
    struct Notified(Arc<AtomicBool>);

    impl Stream for Notified {
        type Item = Result<Bytes, BoxError>;

        fn poll_next(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            Poll::Pending
        }
    }

    impl Drop for Notified {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    fn notified() -> (BodyStream, Arc<AtomicBool>) {
        let dropped = Arc::new(AtomicBool::new(false));
        (BodyStream::new(Notified(dropped.clone())), dropped.clone())
    }

    /// Replacing the body with `None` drops the stream it held.
    #[test]
    fn setting_the_body_to_none_drops_the_stream() {
        let (body, dropped) = notified();
        let mut result = Owned(Some(body));
        assert!(!dropped.load(Ordering::SeqCst));

        result.set_body(None);
        assert!(dropped.load(Ordering::SeqCst));
    }

    /// `close_body` drops the stream and leaves the result without a body.
    #[test]
    fn close_body_drops_the_stream() {
        let (body, dropped) = notified();
        let mut result = Owned(Some(body));

        result.close_body();
        assert!(dropped.load(Ordering::SeqCst));
        assert!(result.take_body().is_none());
    }

    /// `close` drops the wrapped producer and keeps the stream usable.
    #[test]
    fn close_drops_the_producer_it_wraps() {
        let (mut body, dropped) = notified();

        body.close();
        assert!(dropped.load(Ordering::SeqCst));
    }
}
