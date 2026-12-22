//! Request body content: [`ByteContent`] is the replayable content descriptor
//! and [`ByteStream`] is the single-pass read cursor. The transport calls
//! [`ByteContent::span_source`] once per HTTP attempt; retries re-read the data
//! from the beginning.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use futures_util::StreamExt;
use futures_util::stream::BoxStream;

use super::{BoxError, ByteStream, StreamObserver};

/// Abstract base for request body content.
///
/// A content descriptor is cheap to share (`Arc<dyn ByteContent>`) and
/// produces a fresh read cursor via [`span_source`](ByteContent::span_source)
/// on every HTTP attempt. One-shot content (non-replayable streams) disables
/// retries.
pub trait ByteContent: Send + Sync {
    /// The content length in bytes, or `None` when unknown. When known, the
    /// SDK sets the Content-Length header; otherwise chunked transfer
    /// encoding may be used.
    fn content_length(&self) -> Option<u64>;

    /// Whether the content can only be consumed once. The SDK does not retry
    /// requests carrying one-shot bodies.
    fn is_one_shot(&self) -> bool;

    /// Creates a new read cursor over this content, starting from the
    /// beginning. Called once per HTTP attempt.
    fn span_source(&self) -> ByteStream;

    /// The whole content, when it already is one in-memory buffer.
    ///
    /// The transport can then send it without a stream wrapper and replay it
    /// itself; cloning `Bytes` only bumps a reference count. A file range or a
    /// stream returns `None`.
    fn as_shared_bytes(&self) -> Option<Bytes> {
        None
    }

    /// The filesystem path of the content, if applicable. Reserved for
    /// transport optimizations such as `sendfile()`.
    fn path(&self) -> Option<&Path> {
        None
    }
}

/// Owning content backed by reference-counted bytes. `Bytes` clones are
/// zero-copy. Always replayable.
pub struct BytesContent {
    data: Bytes,
}

impl BytesContent {
    pub fn new(data: impl Into<Bytes>) -> Self {
        Self { data: data.into() }
    }
}

impl ByteContent for BytesContent {
    fn content_length(&self) -> Option<u64> {
        Some(self.data.len() as u64)
    }

    fn is_one_shot(&self) -> bool {
        false
    }

    fn span_source(&self) -> ByteStream {
        let data = self.data.clone();
        // Windows of [`BODY_CHUNK_SIZE`] bytes, each taken by [`Bytes::slice`]
        // without copying.
        ByteStream::new(futures_util::stream::iter(
            (0..data.len().div_ceil(BODY_CHUNK_SIZE)).map(move |index| {
                let start = index * BODY_CHUNK_SIZE;
                Ok::<_, BoxError>(data.slice(start..(start + BODY_CHUNK_SIZE).min(data.len())))
            }),
        ))
    }

    fn as_shared_bytes(&self) -> Option<Bytes> {
        Some(self.data.clone())
    }
}

/// Owning content backed by a filesystem path.
///
/// Each [`span_source`](ByteContent::span_source) opens a new file handle
/// positioned at `offset`, making file content safe for retries and
/// concurrent reads. `length` limits how many bytes are read.
pub struct FileContent {
    path: PathBuf,
    offset: u64,
    length: Option<u64>,
}

impl FileContent {
    /// Creates file content over `[offset, offset + length)`. The file size
    /// is probed, the offset is clamped to it and the length defaults to the
    /// remaining bytes. If the file cannot be stat'ed, the length stays
    /// unknown and the offset resets to 0.
    pub fn new(path: impl Into<PathBuf>, offset: u64, length: Option<u64>) -> Self {
        let path = path.into();
        match std::fs::metadata(&path) {
            Ok(meta) => {
                let size = meta.len();
                let offset = offset.min(size);
                let remaining = size - offset;
                let length = Some(match length {
                    Some(len) => remaining.min(len),
                    None => remaining,
                });
                Self {
                    path,
                    offset,
                    length,
                }
            }
            Err(_) => Self {
                path,
                offset: 0,
                length: None,
            },
        }
    }

    /// Creates file content over the whole file.
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        Self::new(path, 0, None)
    }
}

/// Bytes per chunk handed to the transport.
pub(crate) const BODY_CHUNK_SIZE: usize = 64 * 1024;

impl ByteContent for FileContent {
    fn content_length(&self) -> Option<u64> {
        self.length
    }

    fn is_one_shot(&self) -> bool {
        false
    }

    fn span_source(&self) -> ByteStream {
        use futures_util::TryStreamExt;
        use tokio_util::codec::{BytesCodec, FramedRead};

        enum State {
            Open {
                path: PathBuf,
                offset: u64,
                remaining: Option<u64>,
            },
            Read {
                framed: FramedRead<tokio::fs::File, BytesCodec>,
                remaining: Option<u64>,
            },
            Done,
        }

        let stream = futures_util::stream::unfold(
            State::Open {
                path: self.path.clone(),
                offset: self.offset,
                remaining: self.length,
            },
            |mut state| async move {
                loop {
                    match state {
                        State::Done => return None,
                        State::Open {
                            path,
                            offset,
                            remaining,
                        } => {
                            let mut file = match tokio::fs::File::open(&path).await {
                                Ok(file) => file,
                                Err(e) => return Some((Err(e), State::Done)),
                            };
                            if offset > 0 {
                                use tokio::io::AsyncSeekExt;
                                if let Err(e) = file.seek(std::io::SeekFrom::Start(offset)).await {
                                    return Some((Err(e), State::Done));
                                }
                            }
                            state = State::Read {
                                framed: FramedRead::with_capacity(
                                    file,
                                    BytesCodec::new(),
                                    BODY_CHUNK_SIZE,
                                ),
                                remaining,
                            };
                        }
                        State::Read {
                            mut framed,
                            mut remaining,
                        } => {
                            if remaining == Some(0) {
                                return None;
                            }
                            match framed.next().await {
                                Some(Ok(chunk)) => {
                                    let mut bytes = chunk.freeze();
                                    if let Some(left) = remaining {
                                        if (bytes.len() as u64) >= left {
                                            bytes = bytes.slice(..left as usize);
                                            remaining = Some(0);
                                        } else {
                                            remaining = Some(left - bytes.len() as u64);
                                        }
                                    }
                                    return Some((Ok(bytes), State::Read { framed, remaining }));
                                }
                                Some(Err(e)) => return Some((Err(e), State::Done)),
                                None => {
                                    // The file ended with bytes of the stated length unread.
                                    if remaining.is_some_and(|left| left > 0) {
                                        return Some((
                                            Err(std::io::Error::new(
                                                std::io::ErrorKind::UnexpectedEof,
                                                "the file ended before its stated length",
                                            )),
                                            State::Done,
                                        ));
                                    }
                                    return None;
                                }
                            }
                        }
                    }
                }
            },
        );
        ByteStream::new(stream.map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>))
    }

    fn path(&self) -> Option<&Path> {
        Some(&self.path)
    }
}

/// Content backed by a shared single-pass stream. Always one-shot.
///
/// The first [`span_source`](ByteContent::span_source) takes the stream;
/// later calls yield an empty cursor.
pub struct StreamContent {
    stream: Arc<Mutex<ByteStream>>,
    length: Option<u64>,
}

impl StreamContent {
    pub fn new(stream: ByteStream, length: Option<u64>) -> Self {
        Self {
            stream: Arc::new(Mutex::new(stream)),
            length,
        }
    }
}

impl ByteContent for StreamContent {
    fn content_length(&self) -> Option<u64> {
        self.length
    }

    fn is_one_shot(&self) -> bool {
        true
    }

    fn span_source(&self) -> ByteStream {
        // A lock poisoned by an unrelated panic still holds a valid stream, so
        // take it rather than panicking inside the request path.
        let mut guard = self.stream.lock().unwrap_or_else(|err| err.into_inner());
        std::mem::replace(&mut *guard, ByteStream::new(futures_util::stream::empty()))
    }
}

/// Zero-length content.
pub struct EmptyContent;

impl ByteContent for EmptyContent {
    fn content_length(&self) -> Option<u64> {
        Some(0)
    }

    fn is_one_shot(&self) -> bool {
        false
    }

    fn span_source(&self) -> ByteStream {
        ByteStream::new(futures_util::stream::empty())
    }

    fn as_shared_bytes(&self) -> Option<Bytes> {
        // An empty buffer, so a bodyless request does not allocate a stream.
        Some(Bytes::new())
    }
}

/// The [`crate::OperationInput`] metadata key that marks a request body as a
/// transfer. The SDK sets it for the operations that carry the caller's data —
/// PutObject, AppendObject and UploadPart. Such a request runs under the
/// transport's absolute span, and a body whose chunks stop moving ends it.
pub const OPM_STREAM_REQUEST: &str = "opm-stream-request";

/// Convenience factories for request bodies.
///
/// Each helper returns an `Arc<dyn ByteContent>`, ready to assign to
/// `OperationInput.body` or a request model's `body` field.
///
/// ```
/// # use alibabacloud_oss_v2::RequestBody;
/// let body = RequestBody::from_string("<xml>...</xml>");
/// assert_eq!(body.content_length(), Some(14));
/// ```
pub struct RequestBody;

impl RequestBody {
    /// Creates owning content from a string.
    pub fn from_string(data: impl Into<String>) -> Arc<dyn ByteContent> {
        Arc::new(BytesContent::new(Bytes::from(data.into())))
    }

    /// Creates owning content from bytes. `Bytes` clones are zero-copy.
    pub fn from_bytes(data: impl Into<Bytes>) -> Arc<dyn ByteContent> {
        Arc::new(BytesContent::new(data))
    }

    /// Creates file content; a new handle is opened on each retry.
    pub fn from_file(path: impl Into<PathBuf>) -> Arc<dyn ByteContent> {
        Arc::new(FileContent::from_path(path))
    }

    /// Creates one-shot content from a single-pass stream.
    pub fn from_stream(stream: ByteStream, length: Option<u64>) -> Arc<dyn ByteContent> {
        Arc::new(StreamContent::new(stream, length))
    }

    /// Creates zero-length content.
    pub fn empty() -> Arc<dyn ByteContent> {
        Arc::new(EmptyContent)
    }
}

/// Content that passes every chunk to `observers`.
///
/// In-memory content is replayed as [`BODY_CHUNK_SIZE`] windows, which
/// [`Bytes::slice`] takes without copying, so the transport pulls the body
/// instead of receiving it whole. That is what makes an observer's byte counts
/// track the transfer, and it is why [`as_shared_bytes`](ByteContent::as_shared_bytes)
/// reports `None` here: the buffer fast path would bypass the observers.
pub(crate) struct TeeContent {
    inner: Arc<dyn ByteContent>,
    observers: Vec<Arc<dyn StreamObserver>>,
}

impl TeeContent {
    pub(crate) fn new(
        inner: Arc<dyn ByteContent>,
        observers: Vec<Arc<dyn StreamObserver>>,
    ) -> Self {
        Self { inner, observers }
    }
}

impl ByteContent for TeeContent {
    fn content_length(&self) -> Option<u64> {
        self.inner.content_length()
    }

    fn is_one_shot(&self) -> bool {
        self.inner.is_one_shot()
    }

    fn span_source(&self) -> ByteStream {
        for observer in &self.observers {
            observer.on_reset();
        }

        let source: BoxStream<'static, Result<Bytes, BoxError>> = match self.inner.as_shared_bytes()
        {
            Some(data) => Box::pin(futures_util::stream::iter(
                (0..data.len().div_ceil(BODY_CHUNK_SIZE)).map(move |index| {
                    let start = index * BODY_CHUNK_SIZE;
                    Ok(data.slice(start..(start + BODY_CHUNK_SIZE).min(data.len())))
                }),
            )),
            None => Box::pin(self.inner.span_source()),
        };

        let observers = self.observers.clone();
        ByteStream::new(source.inspect(move |item| {
            if let Ok(data) = item {
                for observer in &observers {
                    observer.on_data(data);
                }
            }
        }))
    }

    fn as_shared_bytes(&self) -> Option<Bytes> {
        None
    }

    /// The path of the wrapped content does not describe this stream: sending it
    /// directly would skip the observers.
    fn path(&self) -> Option<&Path> {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::Ordering;

    use super::*;

    async fn drain(mut stream: ByteStream) -> Vec<u8> {
        let mut data = Vec::new();
        while let Some(chunk) = stream.next().await {
            data.extend_from_slice(&chunk.unwrap());
        }
        data
    }

    #[tokio::test]
    async fn bytes_content_spans_replay() {
        let content = BytesContent::new(Bytes::from("hello"));
        assert_eq!(content.content_length(), Some(5));
        assert!(!content.is_one_shot());
        assert_eq!(drain(content.span_source()).await, b"hello");
        // A second span re-reads from the beginning.
        assert_eq!(drain(content.span_source()).await, b"hello");
    }

    #[tokio::test]
    async fn stream_content_is_one_shot() {
        let stream = ByteStream::new(futures_util::stream::once(async {
            Ok(Bytes::from("hello"))
        }));
        let content = StreamContent::new(stream, Some(5));
        assert_eq!(content.content_length(), Some(5));
        assert!(content.is_one_shot());
        assert_eq!(drain(content.span_source()).await, b"hello");
        // The stream was taken; a second span is empty.
        assert!(drain(content.span_source()).await.is_empty());
    }

    #[tokio::test]
    async fn empty_content() {
        let content = EmptyContent;
        assert_eq!(content.content_length(), Some(0));
        assert!(!content.is_one_shot());
        assert!(drain(content.span_source()).await.is_empty());
    }

    #[tokio::test]
    async fn file_content_offset_and_length() {
        let dir = std::env::temp_dir().join("oss_byte_content_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("data.bin");
        std::fs::write(&path, b"0123456789").unwrap();

        let whole = FileContent::from_path(&path);
        assert_eq!(whole.content_length(), Some(10));
        assert_eq!(whole.path(), Some(path.as_path()));
        assert_eq!(drain(whole.span_source()).await, b"0123456789");
        // Replays re-open the file.
        assert_eq!(drain(whole.span_source()).await, b"0123456789");

        // A multipart-style part: bytes [2, 6).
        let part = FileContent::new(&path, 2, Some(4));
        assert_eq!(part.content_length(), Some(4));
        assert_eq!(drain(part.span_source()).await, b"2345");

        // Offset clamped to the file size; length capped to the remainder.
        let clamped = FileContent::new(&path, 20, Some(100));
        assert_eq!(clamped.content_length(), Some(0));
        assert!(drain(clamped.span_source()).await.is_empty());

        // Missing file: unknown length, offset reset.
        let missing = FileContent::new(dir.join("missing.bin"), 5, None);
        assert_eq!(missing.content_length(), None);

        std::fs::remove_dir_all(&dir).ok();
    }

    /// A file truncated after the length was probed ends the stream with a failure
    /// rather than as a body that was read to its end.
    #[tokio::test]
    async fn file_content_reports_a_body_shorter_than_its_stated_length() {
        let dir = std::env::temp_dir().join("oss_byte_content_short_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("short.bin");
        std::fs::write(&path, b"0123456789").unwrap();

        let content = FileContent::from_path(&path);
        assert_eq!(content.content_length(), Some(10));
        std::fs::write(&path, b"0123").unwrap();

        let mut stream = content.span_source();
        assert_eq!(
            stream.next().await.expect("a chunk").expect("no failure"),
            Bytes::from_static(b"0123")
        );
        let err = stream
            .next()
            .await
            .expect("the short body is reported")
            .expect_err("the file gave fewer bytes than it stated");
        let io_error = err
            .downcast_ref::<std::io::Error>()
            .expect("the failure is an io error");
        assert_eq!(io_error.kind(), std::io::ErrorKind::UnexpectedEof);
        assert!(
            stream.next().await.is_none(),
            "the stream ends after the failure"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    /// Content whose probe never yielded a length is not held to one: reading it
    /// to the end succeeds across several chunks.
    #[tokio::test]
    async fn file_content_without_a_stated_length_reads_to_the_end() {
        let dir = std::env::temp_dir().join("oss_byte_content_unstated_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("unstated.bin");
        let data: Vec<u8> = (0..BODY_CHUNK_SIZE + 7).map(|i| i as u8).collect();
        std::fs::write(&path, &data).unwrap();

        // The shape left by a failed probe in `FileContent::new`.
        let content = FileContent {
            path: path.clone(),
            offset: 0,
            length: None,
        };
        assert_eq!(content.content_length(), None);
        assert_eq!(drain(content.span_source()).await, data);
        // A retry of the same body ends the same way.
        assert_eq!(drain(content.span_source()).await, data);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn file_content_reads_in_large_chunks() {
        let dir = std::env::temp_dir().join("oss_chunk_size_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("chunks.bin");
        std::fs::write(&path, vec![b'a'; 512 * 1024]).unwrap();

        let mut stream = FileContent::from_path(&path).span_source();
        let mut chunks = 0;
        let mut total = 0;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.unwrap();
            if chunks == 0 {
                assert_eq!(chunk.len(), 64 * 1024);
            }
            total += chunk.len();
            chunks += 1;
        }
        assert_eq!(total, 512 * 1024);
        assert_eq!(chunks, 8);

        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn in_memory_content_reads_in_body_windows() {
        let whole = Bytes::from(vec![b'w'; 2 * BODY_CHUNK_SIZE + 7]);
        let content = BytesContent::new(whole.clone());

        let mut sizes = Vec::new();
        let mut stream = content.span_source();
        while let Some(chunk) = stream.next().await {
            sizes.push(chunk.expect("a window").len());
        }
        assert_eq!(sizes, [BODY_CHUNK_SIZE, BODY_CHUNK_SIZE, 7]);
    }

    #[test]
    fn as_shared_bytes_covers_one_contiguous_buffer() {
        let data = Bytes::from_static(b"hello");
        assert_eq!(
            BytesContent::new(data.clone()).as_shared_bytes(),
            Some(data)
        );
        assert_eq!(EmptyContent.as_shared_bytes(), Some(Bytes::new()));

        // A file range and a stream are not a buffer in memory, so the transport
        // keeps reading them through a cursor.
        assert_eq!(
            FileContent::new("missing.bin", 0, None).as_shared_bytes(),
            None
        );
        let stream = StreamContent::new(
            ByteStream::new(futures_util::stream::once(async {
                Ok(Bytes::from("hello"))
            })),
            Some(5),
        );
        assert_eq!(stream.as_shared_bytes(), None);
    }

    #[test]
    fn request_body_factories() {
        assert_eq!(RequestBody::from_string("hello").content_length(), Some(5));
        assert_eq!(
            RequestBody::from_string("hello").as_shared_bytes(),
            Some(Bytes::from_static(b"hello"))
        );
        assert_eq!(
            RequestBody::from_bytes(Bytes::from_static(b"hello")).content_length(),
            Some(5)
        );
        assert_eq!(RequestBody::empty().content_length(), Some(0));
        let stream = ByteStream::new(futures_util::stream::empty());
        let body = RequestBody::from_stream(stream, None);
        assert!(body.is_one_shot());
        assert_eq!(body.content_length(), None);
    }

    /// Records the chunk sizes and the number of resets it is given.
    #[derive(Default)]
    struct Recorder {
        sizes: Mutex<Vec<usize>>,
        resets: std::sync::atomic::AtomicUsize,
    }

    impl StreamObserver for Recorder {
        fn on_data(&self, data: &[u8]) {
            self.sizes
                .lock()
                .unwrap_or_else(|error| error.into_inner())
                .push(data.len());
        }

        fn on_reset(&self) {
            self.resets.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[tokio::test]
    async fn tee_content_windows_in_memory_content() {
        let whole = Bytes::from(vec![b'x'; 2 * BODY_CHUNK_SIZE + 5]);
        let recorder = Arc::new(Recorder::default());
        let content = TeeContent::new(
            Arc::new(BytesContent::new(whole.clone())),
            vec![recorder.clone()],
        );

        assert_eq!(content.content_length(), Some(whole.len() as u64));
        assert!(!content.is_one_shot());
        // The buffer fast path would skip the observers.
        assert_eq!(content.as_shared_bytes(), None);
        assert_eq!(content.path(), None);

        assert_eq!(drain(content.span_source()).await, whole);
        assert_eq!(
            *recorder.sizes.lock().unwrap(),
            [BODY_CHUNK_SIZE, BODY_CHUNK_SIZE, 5]
        );
        assert_eq!(recorder.resets.load(Ordering::Relaxed), 1);

        // A retry re-reads from the beginning and resets the observers.
        assert_eq!(drain(content.span_source()).await, whole);
        assert_eq!(recorder.resets.load(Ordering::Relaxed), 2);
        assert_eq!(recorder.sizes.lock().unwrap().len(), 6);
    }

    #[tokio::test]
    async fn tee_content_keeps_the_chunks_of_a_stream() {
        let recorder = Arc::new(Recorder::default());
        let stream = StreamContent::new(
            ByteStream::new(futures_util::stream::iter([
                Ok::<_, BoxError>(Bytes::from_static(b"hello")),
                Ok(Bytes::from_static(b"world")),
            ])),
            Some(10),
        );
        let content = TeeContent::new(Arc::new(stream), vec![recorder.clone()]);

        assert!(content.is_one_shot());
        assert_eq!(drain(content.span_source()).await, b"helloworld");
        assert_eq!(*recorder.sizes.lock().unwrap(), [5, 5]);
    }

    #[tokio::test]
    async fn tee_content_without_observers_passes_the_body_through() {
        let whole = Bytes::from(vec![b'y'; BODY_CHUNK_SIZE + 3]);
        let content = TeeContent::new(Arc::new(BytesContent::new(whole.clone())), Vec::new());

        assert_eq!(content.content_length(), Some(whole.len() as u64));
        assert_eq!(drain(content.span_source()).await, whole);
    }

    #[tokio::test]
    async fn tee_content_feeds_every_observer() {
        let first = Arc::new(Recorder::default());
        let second = Arc::new(Recorder::default());
        let whole = Bytes::from(vec![b'z'; BODY_CHUNK_SIZE + 3]);
        let content = TeeContent::new(
            Arc::new(BytesContent::new(whole.clone())),
            vec![first.clone(), second.clone()],
        );

        assert_eq!(drain(content.span_source()).await, whole);
        assert_eq!(*first.sizes.lock().unwrap(), [BODY_CHUNK_SIZE, 3]);
        assert_eq!(*second.sizes.lock().unwrap(), *first.sizes.lock().unwrap());
        assert_eq!(first.resets.load(Ordering::Relaxed), 1);
        assert_eq!(second.resets.load(Ordering::Relaxed), 1);
    }
}
