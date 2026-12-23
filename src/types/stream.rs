//! Body streams and the read surface of a result model.
//!
//! [`ByteStream`] reads a request body, [`BodyStream`] reads a streamed response
//! body, and [`ResponseBody`] is the body as the transport returned it.
//! A result that carries a stream hands it out by reference, and a chunk is
//! taken with [`futures_util::StreamExt::next`] or
//! [`futures_util::TryStreamExt::try_next`]. A stream is always present, and one
//! with nothing to read ends at once. A response body read as bytes instead of
//! chunks goes through [`BodyStream::into_async_read`].

use bytes::Bytes;
use futures_util::Stream;
use futures_util::StreamExt;
use futures_util::TryStreamExt;
use futures_util::io::AsyncRead;
use std::fmt;
use std::io;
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
}

impl Default for Chunks {
    /// The stream with no chunks.
    fn default() -> Self {
        Self(Box::pin(futures_util::stream::empty()))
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
/// [`default`](Default::default) is a stream with no chunks.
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
    /// use alibabacloud_oss_v2::BodyStream;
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
        self.0 = Chunks::default();
    }

    /// The body as a reader, for a consumer that reads bytes rather than chunks.
    ///
    /// The reader holds this stream and nothing else. Dropping it stops the transfer, as
    /// closing the stream does.
    ///
    /// ```
    /// use alibabacloud_oss_v2::BodyStream;
    /// use bytes::Bytes;
    /// use futures_util::io::AsyncReadExt;
    ///
    /// # tokio_test::block_on(async {
    /// type BoxError = Box<dyn std::error::Error + Send + Sync>;
    /// let body = BodyStream::new(futures_util::stream::iter(vec![
    ///     Ok::<_, BoxError>(Bytes::from_static(b"pay")),
    ///     Ok(Bytes::from_static(b"load")),
    /// ]));
    /// let mut data = Vec::new();
    /// body.into_async_read().read_to_end(&mut data).await.unwrap();
    /// assert_eq!(data, b"payload");
    /// # });
    /// ```
    pub fn into_async_read(self) -> impl AsyncRead + Unpin + Send {
        self.0.map_err(io::Error::other).into_async_read()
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

impl Default for BodyStream {
    /// A body with no chunks, which reads as finished.
    fn default() -> Self {
        Self(Chunks::default())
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

    /// Stands in for a result model, with the accessors `GetObjectResult` offers.
    #[derive(Default)]
    struct Reader {
        body: BodyStream,
    }

    impl Reader {
        fn body_mut(&mut self) -> &mut BodyStream {
            &mut self.body
        }

        fn take_body(&mut self) -> BodyStream {
            std::mem::take(&mut self.body)
        }
    }

    fn reader(chunks: &[&'static str]) -> Reader {
        Reader {
            body: streamed(chunks),
        }
    }

    /// A default stream is one with no chunks, and reading it ends at once.
    #[tokio::test]
    async fn a_default_body_reads_as_finished() {
        let mut body = BodyStream::default();
        assert_eq!(body.size_hint(), (0, Some(0)));
        assert!(body.next().await.is_none());
        assert!(body.next().await.is_none());

        let mut taken = Reader::default().take_body();
        assert!(taken.next().await.is_none());
        assert!(taken.drain(0).await.unwrap().is_empty());
    }

    /// Chunks come from the stream the result holds by reference, and a drained
    /// stream reads as nothing.
    #[tokio::test]
    async fn reads_go_through_the_borrowed_stream() {
        let mut result = reader(&["a", "b"]);
        let mut data = Vec::new();
        while let Some(chunk) = result.body_mut().next().await {
            data.extend_from_slice(&chunk.unwrap());
        }
        assert_eq!(data, b"ab");
        assert!(
            result.body_mut().next().await.is_none(),
            "the stream stays with the result"
        );

        let mut empty = Reader::default();
        assert!(empty.body_mut().next().await.is_none());
        assert!(empty.take_body().next().await.is_none());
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

    /// Taking the body moves the stream out; dropping what was taken releases
    /// the transport behind it.
    #[test]
    fn taking_the_body_moves_the_stream_out() {
        let (body, dropped) = notified();
        let mut result = Reader { body };
        assert!(!dropped.load(Ordering::SeqCst));

        let taken = result.take_body();
        assert!(!dropped.load(Ordering::SeqCst), "the taken stream owns it");
        drop(taken);
        assert!(dropped.load(Ordering::SeqCst));
    }

    /// An empty stream takes the place of a taken one, so the result keeps a body
    /// that reads as finished.
    #[tokio::test]
    async fn a_taken_body_leaves_an_empty_stream() {
        let mut result = reader(&["a", "b"]);
        let taken = result.take_body();
        assert_eq!(taken.drain(0).await.unwrap(), Bytes::from_static(b"ab"));

        assert!(result.body_mut().next().await.is_none());
        result.body_mut().close();
        assert!(result.body_mut().next().await.is_none());
        assert!(result.take_body().next().await.is_none());
    }

    /// Leaving a read loop early is done through the borrowed stream.
    #[tokio::test]
    async fn closing_the_result_stream_stops_the_reads() {
        let mut result = reader(&["a", "b"]);
        assert!(result.body_mut().next().await.is_some());

        result.body_mut().close();
        assert!(result.body_mut().next().await.is_none());
        assert!(
            result.body_mut().next().await.is_none(),
            "the stream stays with the result"
        );
    }

    /// Releases the second chunk on a flag, standing in for a body that is slow
    /// rather than finished.
    struct Gate {
        ready: bool,
        waker: Option<std::task::Waker>,
    }

    struct Gated {
        emitted: bool,
        shared: Arc<std::sync::Mutex<Gate>>,
    }

    impl Stream for Gated {
        type Item = Result<Bytes, BoxError>;

        fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
            if !self.emitted {
                self.emitted = true;
                return Poll::Ready(Some(Ok(Bytes::from_static(b"a"))));
            }
            let mut gate = self.shared.lock().unwrap_or_else(|err| err.into_inner());
            if gate.ready {
                return Poll::Ready(Some(Ok(Bytes::from_static(b"b"))));
            }
            gate.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }

    /// A read that holds the stream by reference cannot strand the body when it
    /// is cancelled: the chunk released afterwards still arrives.
    #[tokio::test]
    async fn a_cancelled_read_keeps_the_stream() {
        let gate = Arc::new(std::sync::Mutex::new(Gate {
            ready: false,
            waker: None,
        }));
        let mut result = Reader {
            body: BodyStream::new(Gated {
                emitted: false,
                shared: gate.clone(),
            }),
        };
        assert_eq!(
            result.body_mut().next().await.unwrap().unwrap(),
            Bytes::from_static(b"a")
        );

        // A caller-side deadline drops a read that is still waiting on the body.
        let _ = tokio::time::timeout(std::time::Duration::from_millis(10), async {
            result.body_mut().next().await
        })
        .await;

        {
            let mut held = gate.lock().unwrap_or_else(|err| err.into_inner());
            held.ready = true;
            if let Some(waker) = held.waker.take() {
                waker.wake();
            }
        }
        assert_eq!(
            result.body_mut().next().await.unwrap().unwrap(),
            Bytes::from_static(b"b"),
            "the chunk the body had left is still reachable"
        );
    }

    /// `close` drops the wrapped producer and keeps the stream usable.
    #[test]
    fn close_drops_the_producer_it_wraps() {
        let (mut body, dropped) = notified();

        body.close();
        assert!(dropped.load(Ordering::SeqCst));
    }

    /// The reader answers a buffer smaller than a chunk and joins what is left over.
    #[tokio::test]
    async fn an_async_read_joins_the_chunks() {
        use futures_util::io::AsyncReadExt;

        let mut reader = streamed(&["pay", "loa", "d"]).into_async_read();
        let mut buf = [0u8; 2];
        assert_eq!(reader.read(&mut buf).await.unwrap(), 2);
        assert_eq!(&buf, b"pa");

        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).await.unwrap();
        assert_eq!(rest, b"yload");
    }

    /// A body with no chunks, taken or left as the result made it, reads as the end.
    #[tokio::test]
    async fn an_async_read_of_an_empty_body_ends_at_once() {
        use futures_util::io::AsyncReadExt;

        let mut reader = streamed(&[]).into_async_read();
        let mut buf = [0u8; 8];
        assert_eq!(reader.read(&mut buf).await.unwrap(), 0);
        assert_eq!(reader.read(&mut buf).await.unwrap(), 0);

        let mut taken = Vec::new();
        Reader::default()
            .take_body()
            .into_async_read()
            .read_to_end(&mut taken)
            .await
            .unwrap();
        assert!(taken.is_empty());
    }

    /// A chunk that fails ends the read, and the chunk error stays reachable.
    #[tokio::test]
    async fn an_async_read_reports_the_chunk_error() {
        use futures_util::io::AsyncReadExt;

        let body = BodyStream::new(futures_util::stream::iter(vec![
            Ok::<_, BoxError>(Bytes::from_static(b"pay")),
            Err("broken pipe".into()),
        ]));
        let mut reader = body.into_async_read();
        let mut read = Vec::new();
        let err = reader.read_to_end(&mut read).await.unwrap_err();

        assert_eq!(
            read, b"pay",
            "the bytes ahead of the failure are handed over"
        );
        assert_eq!(err.kind(), io::ErrorKind::Other);
        assert_eq!(err.get_ref().unwrap().to_string(), "broken pipe");
    }

    /// A read cancelled while it waits on the body keeps the chunk released afterwards.
    #[tokio::test]
    async fn a_cancelled_read_keeps_the_bytes() {
        use futures_util::io::AsyncReadExt;

        let gate = Arc::new(std::sync::Mutex::new(Gate {
            ready: false,
            waker: None,
        }));
        let mut reader = BodyStream::new(Gated {
            emitted: false,
            shared: gate.clone(),
        })
        .into_async_read();

        let mut buf = [0u8; 8];
        assert_eq!(reader.read(&mut buf).await.unwrap(), 1);
        assert_eq!(&buf[..1], b"a");

        // A caller-side deadline drops a read that is still waiting on the body.
        let _ =
            tokio::time::timeout(std::time::Duration::from_millis(10), reader.read(&mut buf)).await;

        {
            let mut held = gate.lock().unwrap_or_else(|err| err.into_inner());
            held.ready = true;
            if let Some(waker) = held.waker.take() {
                waker.wake();
            }
        }
        assert_eq!(reader.read(&mut buf).await.unwrap(), 1);
        assert_eq!(&buf[..1], b"b", "the released chunk is still in the reader");
    }

    /// Dropping the reader releases the transport behind the body, as `close` does.
    #[test]
    fn dropping_the_reader_releases_the_stream() {
        let (body, dropped) = notified();
        let reader = body.into_async_read();
        assert!(!dropped.load(Ordering::SeqCst));

        drop(reader);
        assert!(dropped.load(Ordering::SeqCst));
    }
}
