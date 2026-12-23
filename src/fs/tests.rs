use std::collections::{HashMap, VecDeque};
use std::io::{ErrorKind, SeekFrom};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use futures_util::{StreamExt, poll, stream};
use http::{HeaderMap, Method, StatusCode};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio::sync::Notify;

use crate::config::Config;
use crate::credential::StaticCredentialsProvider;
use crate::retry::Standard;
use crate::transport::{HttpTransport, RequestMessage, RequestOptions, ResponseMessage};
use crate::{BodyStream, ResponseBody, ServiceError};

use super::*;

struct Reply {
    status: u16,
    headers: HeaderMap,
    chunks: Vec<Result<Bytes, BoxError>>,
    gate: Option<Arc<Notify>>,
    body_gate: Option<Arc<Notify>>,
}

impl Reply {
    fn full(total: usize, data: &'static [u8]) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert("content-length", total.into());
        headers.insert("etag", "\"stable\"".parse().unwrap());
        Self {
            status: 200,
            headers,
            chunks: vec![Ok(Bytes::from_static(data))],
            gate: None,
            body_gate: None,
        }
    }

    fn from_start(total: usize, data: &'static [u8]) -> Self {
        let mut reply = Self::partial(&format!("bytes 0-{}/{total}", total - 1), data);
        reply.headers.insert("content-length", total.into());
        reply
    }

    fn partial(content_range: &str, data: &'static [u8]) -> Self {
        let mut reply = Self::full(data.len(), data);
        reply.status = 206;
        reply
            .headers
            .insert("content-range", content_range.parse().unwrap());
        reply
    }

    fn object_range(object: &Bytes, range: &str) -> Self {
        let (start, last) = range
            .strip_prefix("bytes=")
            .unwrap()
            .split_once('-')
            .unwrap();
        let start: usize = start.parse().unwrap();
        let end = if last.is_empty() {
            object.len()
        } else {
            last.parse::<usize>().unwrap() + 1
        };
        assert!(start < end && end <= object.len(), "invalid range {range}");
        let mut reply = Self::partial(&format!("bytes {start}-{}/{}", end - 1, object.len()), b"");
        reply.headers.insert("content-length", (end - start).into());
        reply.chunks = (start..end)
            .step_by(3)
            .map(|pos| Ok(object.slice(pos..(pos + 3).min(end))))
            .collect();
        reply
    }

    fn broken(mut self) -> Self {
        self.chunks
            .push(Err(std::io::Error::from(ErrorKind::ConnectionReset).into()));
        self
    }
}

#[derive(Clone, Debug)]
struct Sent {
    method: Method,
    range: Option<String>,
    target: String,
    read_write_timeout: Option<Duration>,
    timeout: Option<Duration>,
}

#[derive(Default)]
struct Script {
    head: Mutex<VecDeque<Reply>>,
    pending: Mutex<HashMap<Option<String>, VecDeque<Reply>>>,
    sent: Mutex<Vec<Sent>>,
    object: Option<Bytes>,
}

impl Script {
    fn new(responses: Vec<(Option<&str>, Reply)>) -> Arc<Self> {
        let mut head = Reply {
            headers: responses[0].1.headers.clone(),
            ..Reply::full(0, b"")
        };
        head.headers.remove("content-range");
        Self::with_head(head, responses)
    }

    fn with_head(mut head: Reply, responses: Vec<(Option<&str>, Reply)>) -> Arc<Self> {
        head.chunks.clear();
        let mut pending = HashMap::<_, VecDeque<_>>::new();
        for (range, reply) in responses {
            pending
                .entry(range.map(str::to_owned))
                .or_default()
                .push_back(reply);
        }
        Arc::new(Self {
            head: Mutex::new(VecDeque::from([head])),
            pending: Mutex::new(pending),
            ..Self::default()
        })
    }

    fn with_object(object: Bytes) -> Arc<Self> {
        Arc::new(Self {
            head: Mutex::new(VecDeque::from([Reply::full(object.len(), b"")])),
            object: Some(object),
            ..Self::default()
        })
    }

    fn ranges(&self) -> Vec<Option<String>> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.method == Method::GET)
            .map(|request| request.range.clone())
            .collect()
    }

    fn assert_ranges(&self, expected: &[Option<&str>]) {
        assert_eq!(
            self.ranges(),
            expected
                .iter()
                .map(|v| v.map(str::to_owned))
                .collect::<Vec<_>>()
        );
    }
}

#[async_trait]
impl HttpTransport for Script {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, BoxError> {
        let header = |key| {
            request
                .headers
                .get(key)
                .map(|value| value.to_str().unwrap().to_owned())
        };
        let range = header("range");
        assert!(header("if-match").is_none());
        assert!(header("if-unmodified-since").is_none());
        if range.is_some() {
            assert_eq!(header("x-oss-range-behavior").as_deref(), Some("standard"));
        }
        let target = request.request_target();
        assert_eq!(header("accept-encoding").as_deref(), Some("identity"));
        self.sent.lock().unwrap().push(Sent {
            method: request.method.clone(),
            range: range.clone(),
            target: target.to_string(),
            read_write_timeout: options.read_write_timeout,
            timeout: options.timeout,
        });
        let reply = match request.method {
            Method::HEAD => {
                assert!(range.is_none());
                self.head
                    .lock()
                    .unwrap()
                    .pop_front()
                    .expect("unexpected HEAD")
            }
            Method::GET => self
                .pending
                .lock()
                .unwrap()
                .get_mut(&range)
                .and_then(VecDeque::pop_front)
                .or_else(|| {
                    self.object.as_ref().map(|object| {
                        Reply::object_range(object, range.as_deref().expect("expected Range GET"))
                    })
                })
                .unwrap_or_else(|| panic!("unexpected GET {range:?}")),
            ref method => panic!("unexpected {method}"),
        };
        if let Some(gate) = reply.gate {
            gate.notified().await;
        }
        let body = if let Some(gate) = reply.body_gate {
            let mut chunks = reply.chunks.into_iter();
            let first = stream::iter(chunks.next());
            let rest = stream::once(async move {
                gate.notified().await;
                stream::iter(chunks)
            });
            BodyStream::new(first.chain(rest.flatten()))
        } else {
            BodyStream::new(stream::iter(reply.chunks))
        };
        Ok(ResponseMessage {
            status: StatusCode::from_u16(reply.status).unwrap(),
            headers: reply.headers,
            body: ResponseBody::Stream(body),
            request_target: target,
        })
    }
}

fn client(mock: Arc<Script>) -> Client {
    Client::new(
        &Config::default()
            .with_region("cn-hangzhou")
            .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
            .with_retryer(Arc::new(Standard::default().with_max_attempts(1)))
            .with_http_transport(mock),
    )
    .unwrap()
}

const BUCKET: &str = "test-bucket";
const KEY: &str = "archive.bin";
const MTIME: &str = "Wed, 21 Oct 2015 07:28:00 GMT";

fn prefetch(prefetch_threshold: u64) -> OpenOptions {
    OpenOptions::default()
        .enable_prefetch(true)
        .chunk_size(3)
        .prefetch_num(2)
        .prefetch_threshold(prefetch_threshold)
}

#[tokio::test]
async fn single_stream_shares_the_cursor_between_the_two_trait_families() {
    let mut initial = Reply::from_start(9, b"abc");
    initial.chunks.push(Ok(Bytes::from_static(b"defghi")));
    let script = Script::new(vec![
        (Some("bytes=0-"), initial),
        (Some("bytes=6-"), Reply::partial("bytes 6-8/9", b"ghi")),
    ]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    assert_eq!(file.metadata().content_length(), Some(9));
    assert_eq!(file.metadata().etag(), Some("\"stable\""));
    assert_eq!(script.sent.lock().unwrap()[0].method, Method::HEAD);
    assert_eq!(file.seek(SeekFrom::End(0)).await.unwrap(), 9);
    let mut bytes = [0; 2];
    assert_eq!(file.read(&mut bytes).await.unwrap(), 0);
    assert_eq!(file.seek(SeekFrom::Start(0)).await.unwrap(), 0);
    assert_eq!(file.read(&mut []).await.unwrap(), 0);
    script.assert_ranges(&[]);
    file.read_exact(&mut bytes).await.unwrap();
    assert_eq!(&bytes, b"ab");
    assert_eq!(
        futures_util::io::AsyncSeekExt::seek(&mut file, SeekFrom::Current(-1))
            .await
            .unwrap(),
        1
    );
    futures_util::io::AsyncReadExt::read_exact(&mut file, &mut bytes)
        .await
        .unwrap();
    assert_eq!(&bytes, b"bc");
    assert_eq!(file.seek(SeekFrom::End(-3)).await.unwrap(), 6);
    script.assert_ranges(&[Some("bytes=0-")]);
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.unwrap();
    assert_eq!(tail, b"ghi");
    script.assert_ranges(&[Some("bytes=0-"), Some("bytes=6-")]);
    assert_eq!(file.seek(SeekFrom::End(10)).await.unwrap(), 19);
    assert_eq!(file.read(&mut bytes).await.unwrap(), 0);
    assert_eq!(
        file.seek(SeekFrom::Current(-20)).await.unwrap_err().kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(file.stream_position().await.unwrap(), 19);
}

#[tokio::test]
async fn reads_and_seeks_match_a_cursor_across_file_modes() {
    enum Step {
        Seek(SeekFrom),
        Read(usize),
    }
    use Step::{Read, Seek};

    let object = Bytes::from((0..37).map(|i| (i * 53 + 7) as u8).collect::<Vec<_>>());
    let steps = [
        Seek(SeekFrom::Start(0)),
        Read(0),
        Read(12),
        Read(3),
        Seek(SeekFrom::Current(-6)),
        Read(8),
        Seek(SeekFrom::Start(1)),
        Read(7),
        Seek(SeekFrom::End(-4)),
        Read(8),
        Read(1),
        Seek(SeekFrom::End(3)),
        Read(2),
        Seek(SeekFrom::Current(-60)),
        Read(2),
        Seek(SeekFrom::Start(0)),
        Read(41),
    ];
    for (mode, options, first_range) in [
        ("single", OpenOptions::default(), "bytes=0-"),
        ("prefetch", prefetch(0).chunk_size(5), "bytes=0-4"),
        (
            "adaptive",
            prefetch(4).chunk_size(5).out_of_order_read_threshold(2),
            "bytes=0-",
        ),
    ] {
        let script = Script::with_object(object.clone());
        let mut file = client(script.clone())
            .open_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        let mut cursor = std::io::Cursor::new(object.as_ref());
        for (index, step) in steps.iter().enumerate() {
            let ranges_before = script.ranges().len();
            match *step {
                Seek(pos) => {
                    let expected = std::io::Seek::seek(&mut cursor, pos).map_err(|e| e.kind());
                    let actual = file.seek(pos).await.map_err(|e| e.kind());
                    assert_eq!(actual, expected, "{mode}, step {index}");
                    assert_eq!(script.ranges().len(), ranges_before, "{mode}, step {index}");
                }
                Read(size) => {
                    let mut expected = vec![0; size];
                    let expected_len = std::io::Read::read(&mut cursor, &mut expected).unwrap();
                    let mut actual = vec![0; size];
                    let mut filled = 0;
                    loop {
                        let count = file.read(&mut actual[filled..]).await.unwrap();
                        filled += count;
                        if count == 0 || filled == size {
                            break;
                        }
                    }
                    assert_eq!(filled, expected_len, "{mode}, step {index}");
                    assert_eq!(
                        actual[..filled],
                        expected[..expected_len],
                        "{mode}, step {index}"
                    );
                    if filled == 0 {
                        assert_eq!(script.ranges().len(), ranges_before, "{mode}, step {index}");
                    }
                }
            }
            assert_eq!(
                file.stream_position().await.unwrap(),
                cursor.position(),
                "{mode}, step {index}"
            );
        }
        assert_eq!(script.ranges()[0].as_deref(), Some(first_range), "{mode}");
    }
}

#[tokio::test]
async fn single_stream_resumes_eof_and_body_errors_at_the_delivered_offset() {
    let mut empty = Reply::partial("bytes 3-8/9", b"defghi");
    empty.chunks = vec![Err(std::io::Error::from(ErrorKind::Other).into())];
    let mut partial = Reply::partial("bytes 3-8/9", b"def");
    partial.headers.insert("content-length", 6.into());
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(9, b"abc").broken()),
        (Some("bytes=3-"), empty),
        (Some("bytes=3-"), partial),
        (Some("bytes=6-"), Reply::partial("bytes 6-8/9", b"ghi")),
    ]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"abcdefghi");
    script.assert_ranges(&[
        Some("bytes=0-"),
        Some("bytes=3-"),
        Some("bytes=3-"),
        Some("bytes=6-"),
    ]);
}

#[tokio::test]
async fn a_resumed_range_cannot_deliver_another_object_or_a_truncated_interval() {
    let mut changed = Reply::partial("bytes 3-5/6", b"BAD");
    changed
        .headers
        .insert("etag", "\"changed\"".parse().unwrap());
    for partial in [
        changed,
        Reply::partial("bytes 3-4/6", b"BA"),
        Reply::full(3, b"BAD"),
    ] {
        let script = Script::new(vec![
            (Some("bytes=0-"), Reply::from_start(6, b"abc").broken()),
            (Some("bytes=3-"), partial),
        ]);
        let mut file = client(script.clone())
            .open_object(BUCKET, KEY)
            .await
            .unwrap();
        let mut bytes = Vec::new();
        assert_eq!(
            file.read_to_end(&mut bytes).await.unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(bytes, b"abc");
        assert_eq!(
            file.read(&mut [0; 1]).await.unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        script.assert_ranges(&[Some("bytes=0-"), Some("bytes=3-")]);
    }
}

#[tokio::test]
async fn head_etag_and_mtime_are_used_without_pinning_the_returned_version() {
    let mut initial = Reply::from_start(6, b"abc").broken();
    initial
        .headers
        .insert("x-oss-version-id", "opened-version".parse().unwrap());
    initial
        .headers
        .insert("last-modified", MTIME.parse().unwrap());
    let mut partial = Reply::partial("bytes 3-5/6", b"def");
    partial
        .headers
        .insert("last-modified", MTIME.parse().unwrap());
    let script = Script::new(vec![
        (Some("bytes=0-"), initial),
        (Some("bytes=3-"), partial),
    ]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"abcdef");
    let sent = script.sent.lock().unwrap();
    assert_eq!(sent.len(), 3);
    assert!(
        sent.iter()
            .all(|request| !request.target.contains("versionId="))
    );
}

#[tokio::test]
async fn no_validator_rejects_even_the_first_read() {
    let mut head = Reply::full(9, b"");
    head.headers.remove("etag");
    head.headers
        .insert("x-oss-version-id", "unused-version".parse().unwrap());
    for options in [OpenOptions::default(), prefetch(0)] {
        let script = Script::with_head(
            Reply {
                headers: head.headers.clone(),
                ..Reply::full(0, b"")
            },
            vec![],
        );
        let mut file = client(script.clone())
            .open_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        assert_eq!(file.read(&mut []).await.unwrap(), 0);
        assert_eq!(
            file.read(&mut [0; 1]).await.unwrap_err().kind(),
            ErrorKind::Unsupported
        );
        script.assert_ranges(&[]);
    }
}

#[tokio::test]
async fn prefetch_is_ordered_bounded_and_survives_a_cancelled_read() {
    let gate = Arc::new(Notify::new());
    let mut first = Reply::partial("bytes 0-2/9", b"abc");
    first.gate = Some(gate.clone());
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(9, b"abcdefghi")),
        (Some("bytes=0-2"), first),
        (Some("bytes=3-5"), Reply::partial("bytes 3-5/9", b"def")),
        (Some("bytes=6-8"), Reply::partial("bytes 6-8/9", b"ghi")),
    ]);
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut bytes = [0; 1];
    {
        let mut read = std::pin::pin!(file.read(&mut bytes));
        assert!(poll!(&mut read).is_pending());
        script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);
        assert!(poll!(&mut read).is_pending());
        script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);
    }
    assert_eq!(bytes, [0]);
    gate.notify_one();
    file.read_exact(&mut bytes).await.unwrap();
    assert_eq!(&bytes, b"a");
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.unwrap();
    assert_eq!(tail, b"bcdefghi");
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5"), Some("bytes=6-8")]);
}

#[tokio::test]
async fn prefetch_delivers_the_head_prefix_and_resumes_from_the_buffered_offset() {
    let gate = Arc::new(Notify::new());
    let mut head = Reply::partial("bytes 0-2/9", b"ab").broken();
    head.headers.insert("content-length", 3.into());
    head.body_gate = Some(gate.clone());
    let script = Script::with_head(
        Reply::full(9, b""),
        vec![
            (Some("bytes=0-2"), head),
            (Some("bytes=3-5"), Reply::partial("bytes 3-5/9", b"def")),
            (Some("bytes=2-2"), Reply::partial("bytes 2-2/9", b"c")),
            (Some("bytes=6-8"), Reply::partial("bytes 6-8/9", b"ghi")),
        ],
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut byte = [0];
    {
        let mut read = std::pin::pin!(file.read(&mut byte));
        assert!(matches!(poll!(&mut read), Poll::Ready(Ok(1))));
    }
    assert_eq!(byte, *b"a");
    assert_eq!(file.stream_position().await.unwrap(), 1);
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);

    gate.notify_one();
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.unwrap();
    assert_eq!(tail, b"bcdefghi");
    script.assert_ranges(&[
        Some("bytes=0-2"),
        Some("bytes=3-5"),
        Some("bytes=2-2"),
        Some("bytes=6-8"),
    ]);
}

#[tokio::test]
async fn prefetch_waits_for_the_head_stream_end_before_advancing_the_window() {
    let gate = Arc::new(Notify::new());
    let mut head = Reply::partial("bytes 0-2/6", b"abc");
    head.body_gate = Some(gate.clone());
    let script = Script::with_head(
        Reply::full(6, b""),
        vec![
            (Some("bytes=0-2"), head),
            (Some("bytes=3-5"), Reply::partial("bytes 3-5/6", b"def")),
        ],
    );
    let mut file = client(script)
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut bytes = [0; 3];
    file.read_exact(&mut bytes).await.unwrap();
    assert_eq!(bytes, *b"abc");
    {
        let mut read = std::pin::pin!(file.read(&mut bytes));
        assert!(poll!(&mut read).is_pending());
    }
    gate.notify_one();
    file.read_exact(&mut bytes).await.unwrap();
    assert_eq!(bytes, *b"def");
    assert_eq!(file.read(&mut bytes).await.unwrap(), 0);
}

#[tokio::test]
async fn prefetch_seek_discards_cached_and_pending_data_from_the_previous_window() {
    let gate = Arc::new(Notify::new());
    let mut first = Reply::partial("bytes 0-2/12", b"abc");
    first.chunks = vec![Ok(Bytes::from_static(b"a")), Ok(Bytes::from_static(b"bc"))];
    first.body_gate = Some(gate.clone());
    let script = Script::with_head(
        Reply::full(12, b""),
        vec![
            (Some("bytes=0-2"), first),
            (Some("bytes=3-5"), Reply::partial("bytes 3-5/12", b"def")),
            (Some("bytes=7-9"), Reply::partial("bytes 7-9/12", b"hij")),
            (Some("bytes=10-11"), Reply::partial("bytes 10-11/12", b"kl")),
        ],
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut byte = [0];
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(byte, *b"a");
    assert_eq!(file.seek(SeekFrom::Start(7)).await.unwrap(), 7);
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);

    gate.notify_one();
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.unwrap();
    assert_eq!(tail, b"hijkl");
    assert_eq!(file.stream_position().await.unwrap(), 12);
    script.assert_ranges(&[
        Some("bytes=0-2"),
        Some("bytes=3-5"),
        Some("bytes=7-9"),
        Some("bytes=10-11"),
    ]);
}

#[tokio::test]
async fn a_prefetched_body_error_is_reported_in_offset_order() {
    let gate = Arc::new(Notify::new());
    let mut first = Reply::partial("bytes 0-2/9", b"abc");
    first.chunks = vec![Ok(Bytes::from_static(b"a")), Ok(Bytes::from_static(b"bc"))];
    first.body_gate = Some(gate.clone());
    let mut second = Reply::partial("bytes 3-5/9", b"def");
    second.chunks = vec![Ok(Bytes::from_static(b"de")), Ok(Bytes::from_static(b"fg"))];
    let script = Script::with_head(
        Reply::full(9, b""),
        vec![
            (Some("bytes=0-2"), first),
            (Some("bytes=3-5"), second),
            (Some("bytes=6-8"), Reply::partial("bytes 6-8/9", b"ghi")),
        ],
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0).prefetch_num(3))
        .await
        .unwrap();
    let mut byte = [0];
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(byte, *b"a");
    {
        let mut read = std::pin::pin!(file.read(&mut byte));
        assert!(poll!(&mut read).is_pending());
    }
    gate.notify_one();
    let mut tail = Vec::new();
    assert_eq!(
        file.read_to_end(&mut tail).await.unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(tail, b"bcde");
    assert_eq!(file.stream_position().await.unwrap(), 5);
    assert_eq!(
        file.read(&mut byte).await.unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5"), Some("bytes=6-8")]);
}

#[tokio::test]
async fn prefetch_rejects_invalid_range_responses_without_delivering_later_bytes() {
    let mut missing_range = Reply::partial("bytes 3-5/9", b"BAD");
    missing_range.headers.remove("content-range");
    let mut wrong_length = Reply::partial("bytes 3-5/9", b"BAD");
    wrong_length.headers.insert("content-length", 2.into());
    for (case, reply, expected_message) in [
        (
            "ignored Range",
            Reply::full(9, b"abcdefghi"),
            "received 200",
        ),
        (
            "missing Content-Range",
            missing_range,
            "invalid Content-Range",
        ),
        (
            "overflowing range end",
            Reply::partial("bytes 3-18446744073709551615/9", b"BAD"),
            "invalid Content-Range",
        ),
        (
            "shorter interval",
            Reply::partial("bytes 3-4/9", b"BA"),
            "unexpected Content-Range or length",
        ),
        (
            "changed total",
            Reply::partial("bytes 3-5/10", b"BAD"),
            "unexpected Content-Range or length",
        ),
        (
            "wrong Content-Length",
            wrong_length,
            "unexpected Content-Range or length",
        ),
    ] {
        let script = Script::with_head(
            Reply::full(9, b""),
            vec![
                (Some("bytes=0-2"), Reply::partial("bytes 0-2/9", b"abc")),
                (Some("bytes=3-5"), reply),
                (Some("bytes=6-8"), Reply::partial("bytes 6-8/9", b"ghi")),
            ],
        );
        let mut file = client(script.clone())
            .open_object_with_options(BUCKET, KEY, &prefetch(0).prefetch_num(3))
            .await
            .unwrap();
        let mut bytes = Vec::new();
        let error = file.read_to_end(&mut bytes).await.unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "{case}: {error}");
        assert!(
            error.to_string().contains(expected_message),
            "{case}: {error}"
        );
        assert_eq!(bytes, b"abc", "{case}");
        assert_eq!(file.stream_position().await.unwrap(), 3, "{case}");
        script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5"), Some("bytes=6-8")]);
    }
}

#[tokio::test]
async fn prefetch_switches_at_the_threshold_and_retries_only_the_segment_suffix() {
    let mut first = Reply::partial("bytes 2-4/9", b"c").broken();
    first.headers.insert("content-length", 3.into());
    let mut no_bytes = Reply::partial("bytes 3-4/9", b"de");
    no_bytes.chunks = vec![Err(std::io::Error::from(ErrorKind::Other).into())];
    let mut early_eof = Reply::partial("bytes 3-4/9", b"de");
    early_eof.chunks.clear();
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(9, b"abcdefghi")),
        (Some("bytes=2-4"), first),
        (Some("bytes=3-4"), no_bytes),
        (Some("bytes=3-4"), early_eof),
        (Some("bytes=3-4"), Reply::partial("bytes 3-4/9", b"de")),
        (Some("bytes=5-7"), Reply::partial("bytes 5-7/9", b"fgh")),
        (Some("bytes=8-8"), Reply::partial("bytes 8-8/9", b"i")),
    ]);
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(2))
        .await
        .unwrap();
    let mut prefix = [0; 2];
    file.read_exact(&mut prefix).await.unwrap();
    assert_eq!(&prefix, b"ab");
    script.assert_ranges(&[Some("bytes=0-")]);
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.unwrap();
    assert_eq!(tail, b"cdefghi");
    let ranges = script.ranges();
    assert_eq!(ranges.len(), 7);
    assert_eq!(
        ranges
            .iter()
            .filter(|range| range.as_deref() == Some("bytes=3-4"))
            .count(),
        3
    );
}

#[tokio::test]
async fn prefetch_seek_drops_old_requests_and_does_not_read_past_a_failed_segment() {
    let mut pending = Reply::partial("bytes 0-2/12", b"abc");
    pending.gate = Some(Arc::new(Notify::new()));
    let mut changed = Reply::partial("bytes 7-9/12", b"BAD");
    changed
        .headers
        .insert("etag", "\"changed\"".parse().unwrap());
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(12, b"abcdefghijkl")),
        (Some("bytes=0-2"), pending),
        (Some("bytes=3-5"), Reply::partial("bytes 3-5/12", b"def")),
        (Some("bytes=7-9"), changed),
        (Some("bytes=10-11"), Reply::partial("bytes 10-11/12", b"kl")),
    ]);
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut bytes = [0; 1];
    {
        let mut read = std::pin::pin!(file.read(&mut bytes));
        assert!(poll!(&mut read).is_pending());
    }
    file.seek(SeekFrom::Start(7)).await.unwrap();
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);
    assert_eq!(
        file.read(&mut bytes).await.unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(bytes, [0]);
    script.assert_ranges(&[
        Some("bytes=0-2"),
        Some("bytes=3-5"),
        Some("bytes=7-9"),
        Some("bytes=10-11"),
    ]);
}

#[test]
fn prefetch_uses_the_sdk_family_defaults() {
    let defaults = OpenOptions::default();
    assert!(!defaults.enable_prefetch);
    assert_eq!(defaults.chunk_size, 6 * 1024 * 1024);
    assert_eq!(defaults.prefetch_num, 3);
    assert_eq!(defaults.prefetch_threshold, 20 * 1024 * 1024);
    assert_eq!(defaults.out_of_order_read_threshold, 3);

    let options = defaults
        .enable_prefetch(true)
        .chunk_size(0)
        .prefetch_num(0)
        .prefetch_threshold(0)
        .out_of_order_read_threshold(0);
    assert!(options.enable_prefetch);
    assert_eq!(options.chunk_size, 6 * 1024 * 1024);
    assert_eq!(options.prefetch_num, 3);
    assert_eq!(options.prefetch_threshold, 0);
    assert_eq!(options.out_of_order_read_threshold, 3);
}

#[tokio::test]
async fn prefetch_restarts_below_out_of_order_threshold_then_stays_single_stream() {
    let mut fallback = Reply::partial("bytes 0-14/15", b"a");
    fallback.headers.insert("content-length", 15.into());
    fallback
        .chunks
        .push(Ok(Bytes::from_static(b"bcdefghijklmno")));
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(15, b"abcdefghijklmno")),
        (Some("bytes=2-4"), Reply::partial("bytes 2-4/15", b"cde")),
        (Some("bytes=5-7"), Reply::partial("bytes 5-7/15", b"fgh")),
        (
            Some("bytes=7-"),
            Reply::partial("bytes 7-14/15", b"hijklmno"),
        ),
        (Some("bytes=9-11"), Reply::partial("bytes 9-11/15", b"jkl")),
        (
            Some("bytes=12-14"),
            Reply::partial("bytes 12-14/15", b"mno"),
        ),
        (Some("bytes=0-"), fallback),
        (
            Some("bytes=5-"),
            Reply::partial("bytes 5-14/15", b"fghijklmno"),
        ),
    ]);
    let options = prefetch(2).out_of_order_read_threshold(2);
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    let mut pair = [0; 2];
    let mut byte = [0];
    file.read_exact(&mut pair).await.unwrap();
    assert_eq!(&pair, b"ab");
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(&byte, b"c");
    file.seek(SeekFrom::Start(8)).await.unwrap();
    assert_eq!(file.read(&mut []).await.unwrap(), 0);
    file.seek(SeekFrom::Start(3)).await.unwrap();
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(&byte, b"d");
    file.seek(SeekFrom::End(0)).await.unwrap();
    assert_eq!(file.read(&mut byte).await.unwrap(), 0);
    script.assert_ranges(&[Some("bytes=0-"), Some("bytes=2-4"), Some("bytes=5-7")]);

    file.seek(SeekFrom::Start(7)).await.unwrap();
    file.read_exact(&mut pair).await.unwrap();
    assert_eq!(&pair, b"hi");
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(&byte, b"j");

    file.seek(SeekFrom::Start(0)).await.unwrap();
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(&byte, b"a");
    file.seek(SeekFrom::Start(5)).await.unwrap();
    let mut rest = Vec::new();
    file.read_to_end(&mut rest).await.unwrap();
    assert_eq!(rest, b"fghijklmno");
    script.assert_ranges(&[
        Some("bytes=0-"),
        Some("bytes=2-4"),
        Some("bytes=5-7"),
        Some("bytes=7-"),
        Some("bytes=9-11"),
        Some("bytes=12-14"),
        Some("bytes=0-"),
        Some("bytes=5-"),
    ]);
}

#[tokio::test]
async fn internal_reader_borrows_the_client_through_prefetch() {
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(9, b"abcdefghi")),
        (Some("bytes=2-4"), Reply::partial("bytes 2-4/9", b"cde")),
        (Some("bytes=5-7"), Reply::partial("bytes 5-7/9", b"fgh")),
        (Some("bytes=8-8"), Reply::partial("bytes 8-8/9", b"i")),
    ]);
    let client = client(script.clone());
    let (metadata, mut reader) =
        open_object_reader(Cow::Borrowed(&client), BUCKET, KEY, &prefetch(0))
            .await
            .unwrap();
    assert_eq!(metadata.content_length(), Some(9));
    reader.seek(SeekFrom::Start(2)).unwrap();
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"cdefghi");
    script.assert_ranges(&[Some("bytes=2-4"), Some("bytes=5-7"), Some("bytes=8-8")]);
}

#[tokio::test]
async fn public_file_can_resume_in_an_independent_task() {
    let script = Script::new(vec![
        (Some("bytes=0-"), Reply::from_start(6, b"abc").broken()),
        (Some("bytes=3-"), Reply::partial("bytes 3-5/6", b"def")),
    ]);
    let client = client(script.clone());
    let mut file = client.open_object(BUCKET, KEY).await.unwrap();
    drop(client);
    let bytes = tokio::spawn(async move {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).await.unwrap();
        bytes
    })
    .await
    .unwrap();
    assert_eq!(bytes, b"abcdef");
    script.assert_ranges(&[Some("bytes=0-"), Some("bytes=3-")]);
}

#[tokio::test]
async fn empty_objects_and_invalid_open_inputs_send_no_gets() {
    let script = Script::with_head(Reply::full(0, b""), vec![]);
    let client = client(script.clone());
    assert!(client.open_object("", KEY).await.is_err());
    assert!(client.open_object(BUCKET, "").await.is_err());
    let invalid = prefetch(0).chunk_size(usize::MAX);
    let Err(error) = client.open_object_with_options(BUCKET, KEY, &invalid).await else {
        panic!("invalid prefetch options succeeded");
    };
    assert_eq!(
        error.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::InvalidInput
    );
    let mut file = client
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    assert_eq!(file.read(&mut [0; 1]).await.unwrap(), 0);
    script.assert_ranges(&[]);
    assert_eq!(script.sent.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn explicit_version_is_sent_when_opening_and_resuming() {
    let mut initial = Reply::from_start(6, b"abc").broken();
    initial
        .headers
        .insert("x-oss-version-id", "reported-version".parse().unwrap());
    let script = Script::new(vec![
        (Some("bytes=0-"), initial),
        (Some("bytes=3-"), Reply::partial("bytes 3-5/6", b"def")),
    ]);
    let options = OpenOptions::default().version_id("requested-version");
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"abcdef");
    script.assert_ranges(&[Some("bytes=0-"), Some("bytes=3-")]);
    let sent = script.sent.lock().unwrap();
    assert!(
        sent.iter()
            .all(|request| request.target.contains("versionId=requested-version"))
    );
}

#[tokio::test]
async fn last_modified_alone_allows_resuming() {
    let mut initial = Reply::from_start(6, b"abc").broken();
    let mut partial = Reply::partial("bytes 3-5/6", b"def");
    for reply in [&mut initial, &mut partial] {
        reply.headers.remove("etag");
        reply
            .headers
            .insert("last-modified", MTIME.parse().unwrap());
    }
    let script = Script::new(vec![
        (Some("bytes=0-"), initial),
        (Some("bytes=3-"), partial),
    ]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"abcdef");
    script.assert_ranges(&[Some("bytes=0-"), Some("bytes=3-")]);
}

#[tokio::test]
async fn first_read_after_seek_requests_only_the_remaining_range() {
    let script = Script::with_head(
        Reply::full(6, b""),
        vec![(Some("bytes=3-"), Reply::partial("bytes 3-5/6", b"def"))],
    );
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    assert_eq!(file.seek(SeekFrom::End(-3)).await.unwrap(), 3);
    script.assert_ranges(&[]);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"def");
    script.assert_ranges(&[Some("bytes=3-")]);
}

#[tokio::test]
async fn open_rejects_invalid_head_content_length() {
    for length in ["", "-1", "+1", "1x", "18446744073709551616"] {
        let mut head = Reply::full(0, b"");
        head.headers
            .insert("content-length", length.parse().unwrap());
        let script = Script::with_head(head, vec![]);
        let error = client(script.clone())
            .open_object(BUCKET, KEY)
            .await
            .expect_err("invalid HEAD Content-Length must fail open");
        let error = error.downcast_ref::<io::Error>().unwrap();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "length {length:?}");
        assert_eq!(error.to_string(), "invalid Content-Length");
        let sent = script.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].method, Method::HEAD);
    }
}

#[tokio::test]
async fn open_requires_a_complete_head_response() {
    let mut partial = Reply::partial("bytes 0-2/6", b"abc");
    partial.status = 200;
    let mut wrong_status = Reply::full(6, b"");
    wrong_status.status = 206;
    for head in [partial, wrong_status] {
        let script = Script::with_head(head, vec![]);
        let error = client(script.clone())
            .open_object(BUCKET, KEY)
            .await
            .expect_err("incomplete HEAD must fail open");
        let error = error.downcast_ref::<io::Error>().unwrap();
        assert_eq!(error.kind(), ErrorKind::InvalidData);
        let sent = script.sent.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].method, Method::HEAD);
    }
}

#[tokio::test]
async fn first_range_supplies_the_length_when_head_omits_it() {
    let mut head = Reply::full(6, b"");
    head.headers.remove("content-length");
    let mut reply = Reply::from_start(6, b"abcdef");
    reply.headers.remove("content-length");
    let script = Script::with_head(head, vec![(Some("bytes=0-"), reply)]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    assert_eq!(file.metadata().content_length(), None);
    assert_eq!(
        file.seek(SeekFrom::End(0)).await.unwrap_err().kind(),
        ErrorKind::Unsupported
    );
    let mut byte = [0];
    file.read_exact(&mut byte).await.unwrap();
    assert_eq!(byte, *b"a");
    assert_eq!(file.seek(SeekFrom::End(0)).await.unwrap(), 6);
    assert_eq!(file.read(&mut byte).await.unwrap(), 0);
    script.assert_ranges(&[Some("bytes=0-")]);
}

#[tokio::test]
async fn first_get_must_match_the_head_metadata() {
    let mut changed = Reply::from_start(3, b"BAD");
    changed
        .headers
        .insert("etag", "\"changed\"".parse().unwrap());
    let mut padded = Reply::from_start(3, b"BAD");
    padded
        .headers
        .insert("etag", "\"stable\" ".parse().unwrap());
    for reply in [
        changed,
        padded,
        Reply::from_start(4, b"BAD!"),
        Reply::full(3, b"BAD"),
    ] {
        let script = Script::with_head(Reply::full(3, b""), vec![(Some("bytes=0-"), reply)]);
        let mut file = client(script.clone())
            .open_object(BUCKET, KEY)
            .await
            .unwrap();
        let mut bytes = Vec::new();
        assert_eq!(
            file.read_to_end(&mut bytes).await.unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        assert!(bytes.is_empty());
        script.assert_ranges(&[Some("bytes=0-")]);
    }
}

#[tokio::test]
async fn resumed_read_rejects_different_mtime_text_even_for_the_same_instant() {
    let mut initial = Reply::from_start(6, b"abc").broken();
    initial
        .headers
        .insert("last-modified", MTIME.parse().unwrap());
    let mut partial = Reply::partial("bytes 3-5/6", b"BAD");
    partial.headers.insert(
        "last-modified",
        "Wed, 21 Oct 2015 07:28:00 UTC".parse().unwrap(),
    );
    let script = Script::new(vec![
        (Some("bytes=0-"), initial),
        (Some("bytes=3-"), partial),
    ]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    assert_eq!(
        file.read_to_end(&mut bytes).await.unwrap_err().kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(bytes, b"abc");
    script.assert_ranges(&[Some("bytes=0-"), Some("bytes=3-")]);
}

#[tokio::test(start_paused = true)]
async fn operation_options_apply_to_head_get_and_resume_requests() {
    let unavailable = || Reply {
        status: 503,
        ..Reply::full(0, b"")
    };
    let script = Script::with_head(
        Reply::full(6, b""),
        vec![
            (Some("bytes=0-"), unavailable()),
            (Some("bytes=0-"), Reply::from_start(6, b"abc").broken()),
            (Some("bytes=3-"), unavailable()),
            (Some("bytes=3-"), Reply::partial("bytes 3-5/6", b"def")),
        ],
    );
    script.head.lock().unwrap().push_front(unavailable());
    let read_write_timeout = Duration::from_secs(7);
    let timeout = Duration::from_secs(19);
    let options = OpenOptions::default().operation_options(
        OperationOptions::default()
            .with_retry_max_attempts(2)
            .with_read_write_timeout(read_write_timeout)
            .with_timeout(timeout),
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"abcdef");
    script.assert_ranges(&[
        Some("bytes=0-"),
        Some("bytes=0-"),
        Some("bytes=3-"),
        Some("bytes=3-"),
    ]);
    let sent = script.sent.lock().unwrap();
    assert_eq!(sent.len(), 6);
    assert!(
        sent[..2]
            .iter()
            .all(|request| request.method == Method::HEAD)
    );
    for request in sent.iter() {
        assert_eq!(request.read_write_timeout, Some(read_write_timeout));
        assert_eq!(request.timeout, Some(timeout));
    }
}

#[tokio::test]
async fn get_response_head_timeout_preserves_the_file_position() {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};

    async fn request_head(socket: &mut BufReader<TcpStream>) -> String {
        let mut head = String::new();
        loop {
            let start = head.len();
            assert_ne!(socket.read_line(&mut head).await.unwrap(), 0);
            if &head[start..] == "\r\n" {
                return head;
            }
        }
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let client = Client::new(
        &Config::default()
            .with_region("cn-hangzhou")
            .with_endpoint(&endpoint)
            .with_use_path_style(true)
            .with_proxy_from_environment(false)
            .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[]))),
    )
    .unwrap();
    let options = OpenOptions::default().operation_options(
        OperationOptions::default()
            .with_retry_max_attempts(1)
            .with_read_write_timeout(Duration::from_millis(500)),
    );
    let peer = async {
        let (socket, _) = listener.accept().await.unwrap();
        let mut socket = BufReader::new(socket);
        let head = request_head(&mut socket).await;
        assert!(head.starts_with("HEAD /test-bucket/archive.bin HTTP/1.1\r\n"));
        socket
            .get_mut()
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nETag: \"stable\"\r\nConnection: close\r\n\r\n")
            .await
            .unwrap();
        let (socket, _) = listener.accept().await.unwrap();
        let mut socket = BufReader::new(socket);
        let head = request_head(&mut socket).await;
        assert!(head.starts_with("GET /test-bucket/archive.bin HTTP/1.1\r\n"));
        assert!(
            head.to_ascii_lowercase()
                .contains("\r\nrange: bytes=3-\r\n")
        );
        socket
    };
    let read = async {
        let mut file = client
            .open_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        assert_eq!(file.seek(SeekFrom::Start(3)).await.unwrap(), 3);
        let mut bytes = Vec::new();
        let error = file.read_to_end(&mut bytes).await.unwrap_err();
        assert!(bytes.is_empty());
        assert_eq!(file.stream_position().await.unwrap(), 3);
        error
    };
    // The join keeps the silent GET connection open until the client finishes reading.
    let (error, _socket) =
        tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(read, peer) })
            .await
            .expect("the GET should time out without a response head");
    assert_eq!(error.kind(), ErrorKind::Other);
    assert!(error.to_string().contains("at byte 3"), "{error}");
    let timeout = std::iter::successors(Some(&error as &dyn std::error::Error), |cause| {
        cause.source()
    })
    .find_map(|cause| cause.downcast_ref::<crate::TransportError>())
    .unwrap_or_else(|| panic!("missing transport timeout: {error}"));
    assert_eq!(timeout.code(), crate::TransportErrorCode::Timeout);
    assert!(
        timeout
            .to_string()
            .contains("500ms elapsed before a response head arrived"),
        "{timeout}"
    );
}

#[tokio::test]
async fn file_requests_normalize_timeout_overrides() {
    let max = Some(Duration::MAX);
    let finite = Some(Duration::from_secs(7));
    let timeout = Some(Duration::from_secs(19));
    for (timeout_only, requested, expected_override) in [
        (false, max, None),
        (true, max, None),
        (true, finite, finite),
        (true, None, None),
    ] {
        let script = Script::new(vec![
            (Some("bytes=0-"), Reply::from_start(6, b"abc").broken()),
            (Some("bytes=3-"), Reply::partial("bytes 3-5/6", b"def")),
        ]);
        let operation_options = OperationOptions {
            timeout_only,
            read_write_timeout: requested,
            timeout,
            ..Default::default()
        };
        let options = OpenOptions::default().operation_options(operation_options);
        assert!(!options.operation_options.timeout_only);
        assert_eq!(
            options.operation_options.read_write_timeout,
            expected_override
        );
        let mut file = client(script.clone())
            .open_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes).await.unwrap();
        assert_eq!(bytes, b"abcdef");
        script.assert_ranges(&[Some("bytes=0-"), Some("bytes=3-")]);
        let sent = script.sent.lock().unwrap();
        assert_eq!(sent.len(), 3);
        assert_eq!(sent[0].method, Method::HEAD);
        for request in sent.iter() {
            assert_eq!(request.read_write_timeout, expected_override);
            assert_eq!(request.timeout, timeout);
        }
    }
}

#[tokio::test]
async fn ordinary_head_still_honors_timeout_only() {
    let script = Script::with_head(Reply::full(6, b""), vec![]);
    let mut head = HeadObjectRequest {
        bucket: Some(BUCKET.to_owned()),
        key: Some(KEY.to_owned()),
        ..Default::default()
    };
    head.set_header("Accept-Encoding", "identity");
    client(script.clone())
        .head_object_with_options(&head, OperationOptions::default().with_timeout_only(true))
        .await
        .unwrap();
    assert_eq!(
        script.sent.lock().unwrap()[0].read_write_timeout,
        Some(Duration::MAX)
    );
}

#[tokio::test]
async fn open_hands_the_head_failure_back_without_asking_for_the_object() {
    let mut head = Reply::full(0, b"");
    head.status = 404;
    let script = Script::with_head(head, vec![]);
    let error = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .expect_err("a HEAD that was refused must fail open");
    let service_error = error.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    script.assert_ranges(&[]);
    let sent = script.sent.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].method, Method::HEAD);
}

#[tokio::test]
async fn metadata_reports_the_head_that_opened_the_file() {
    let mut head = Reply::full(9, b"");
    head.headers
        .insert("x-oss-version-id", "listed-version".parse().unwrap());
    head.headers.insert("last-modified", MTIME.parse().unwrap());
    head.headers
        .insert("content-type", "application/octet-stream".parse().unwrap());
    let script = Script::with_head(head, vec![]);
    let file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    assert_eq!(file.metadata().content_length(), Some(9));
    assert_eq!(file.metadata().etag(), Some("\"stable\""));
    assert_eq!(file.metadata().version_id(), Some("listed-version"));
    assert_eq!(file.metadata().headers().get("Last-Modified"), Some(MTIME));
    assert_eq!(
        file.metadata().headers().get("Content-Type"),
        Some("application/octet-stream")
    );
    assert!(
        file.metadata()
            .headers()
            .get("x-oss-storage-class")
            .is_none()
    );
    script.assert_ranges(&[]);
}

#[tokio::test]
async fn debug_reports_only_the_file_length_and_cursor() {
    let script = Script::with_head(Reply::full(6, b""), vec![]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    assert_eq!(
        format!("{file:?}"),
        "ReadOnlyFile { len: Some(6), position: 0 }"
    );
    file.seek(SeekFrom::Start(4)).await.unwrap();
    assert_eq!(
        format!("{file:?}"),
        "ReadOnlyFile { len: Some(6), position: 4 }"
    );
    script.assert_ranges(&[]);
}

#[tokio::test]
async fn a_body_beyond_the_declared_length_ends_the_read() {
    let mut initial = Reply::from_start(6, b"abcdef");
    initial.chunks.push(Ok(Bytes::from_static(b"g")));
    let script = Script::new(vec![(Some("bytes=0-"), initial)]);
    let mut file = client(script.clone())
        .open_object(BUCKET, KEY)
        .await
        .unwrap();
    let mut bytes = Vec::new();
    let error = file.read_to_end(&mut bytes).await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(
        error.to_string().contains("exceeded its declared length"),
        "{error}"
    );
    assert_eq!(bytes, b"abcdef");
    assert_eq!(file.stream_position().await.unwrap(), 6);
    script.assert_ranges(&[Some("bytes=0-")]);
}

#[tokio::test]
async fn a_prefetched_range_beyond_its_end_is_not_delivered() {
    let mut first = Reply::partial("bytes 0-2/9", b"abc");
    first.chunks = vec![Ok(Bytes::from_static(b"abc")), Ok(Bytes::from_static(b"d"))];
    let script = Script::with_head(
        Reply::full(9, b""),
        vec![
            (Some("bytes=0-2"), first),
            (Some("bytes=3-5"), Reply::partial("bytes 3-5/9", b"def")),
        ],
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut bytes = Vec::new();
    let error = file.read_to_end(&mut bytes).await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(
        error
            .to_string()
            .contains("prefetched range at byte 0 exceeded its length"),
        "{error}"
    );
    assert_eq!(bytes, b"abc");
    assert_eq!(file.stream_position().await.unwrap(), 3);
    script.assert_ranges(&[Some("bytes=0-2"), Some("bytes=3-5")]);
}

#[tokio::test]
async fn futures_util_drives_the_prefetch_window() {
    let script = Script::with_head(
        Reply::full(12, b""),
        vec![
            (Some("bytes=0-2"), Reply::partial("bytes 0-2/12", b"abc")),
            (Some("bytes=3-5"), Reply::partial("bytes 3-5/12", b"def")),
            (Some("bytes=6-8"), Reply::partial("bytes 6-8/12", b"ghi")),
            (Some("bytes=9-11"), Reply::partial("bytes 9-11/12", b"jkl")),
            (Some("bytes=7-9"), Reply::partial("bytes 7-9/12", b"hij")),
            (Some("bytes=10-11"), Reply::partial("bytes 10-11/12", b"kl")),
        ],
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    let mut bytes = Vec::new();
    futures_util::io::AsyncReadExt::read_to_end(&mut file, &mut bytes)
        .await
        .unwrap();
    assert_eq!(bytes, b"abcdefghijkl");
    assert_eq!(
        futures_util::io::AsyncSeekExt::seek(&mut file, SeekFrom::Start(7))
            .await
            .unwrap(),
        7
    );
    let mut tail = Vec::new();
    futures_util::io::AsyncReadExt::read_to_end(&mut file, &mut tail)
        .await
        .unwrap();
    assert_eq!(tail, b"hijkl");
    assert_eq!(
        futures_util::io::AsyncSeekExt::stream_position(&mut file)
            .await
            .unwrap(),
        12
    );
    script.assert_ranges(&[
        Some("bytes=0-2"),
        Some("bytes=3-5"),
        Some("bytes=6-8"),
        Some("bytes=9-11"),
        Some("bytes=7-9"),
        Some("bytes=10-11"),
    ]);
}

#[tokio::test]
async fn oversized_prefetch_windows_are_refused_before_the_head() {
    let megabyte = 1024 * 1024;
    for options in [
        prefetch(0).prefetch_num(33),
        prefetch(0).chunk_size(64 * megabyte),
        prefetch(0).chunk_size(32 * megabyte).prefetch_num(3),
        prefetch(0).chunk_size(usize::MAX).prefetch_num(usize::MAX),
    ] {
        let error = options.validate().unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        let script = Script::with_head(Reply::full(9, b""), vec![]);
        let Err(error) = client(script.clone())
            .open_object_with_options(BUCKET, KEY, &options)
            .await
        else {
            panic!("an oversized prefetch window opened");
        };
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().kind(),
            ErrorKind::InvalidInput
        );
        assert!(script.sent.lock().unwrap().is_empty());
    }

    // A window of exactly the supported size opens, and a disabled prefetch is never measured.
    prefetch(0)
        .chunk_size(32 * megabyte)
        .prefetch_num(2)
        .validate()
        .unwrap();
    OpenOptions::default()
        .chunk_size(usize::MAX)
        .prefetch_num(usize::MAX)
        .validate()
        .unwrap();
}

#[tokio::test]
async fn prefetch_waits_for_a_length_the_head_omitted() {
    let mut head = Reply::full(9, b"");
    head.headers.remove("content-length");
    let mut initial = Reply::from_start(9, b"abcdefghi");
    initial.headers.remove("content-length");
    let script = Script::with_head(
        head,
        vec![
            (Some("bytes=0-"), initial),
            (Some("bytes=0-2"), Reply::partial("bytes 0-2/9", b"abc")),
            (Some("bytes=3-5"), Reply::partial("bytes 3-5/9", b"def")),
            (Some("bytes=6-8"), Reply::partial("bytes 6-8/9", b"ghi")),
        ],
    );
    let mut file = client(script.clone())
        .open_object_with_options(BUCKET, KEY, &prefetch(0))
        .await
        .unwrap();
    assert_eq!(file.metadata().content_length(), None);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await.unwrap();
    assert_eq!(bytes, b"abcdefghi");
    assert_eq!(file.seek(SeekFrom::End(0)).await.unwrap(), 9);
    // The answer that carries the length is cancelled un-read, and the window
    // opens at the same offset.
    script.assert_ranges(&[
        Some("bytes=0-"),
        Some("bytes=0-2"),
        Some("bytes=3-5"),
        Some("bytes=6-8"),
    ]);
}

#[tokio::test]
async fn copying_a_file_walks_the_object_from_wherever_the_cursor_stands() {
    let object = Bytes::from((0..100).map(|i| (i * 31 + 5) as u8).collect::<Vec<_>>());
    for (mode, options) in [
        ("single", OpenOptions::default()),
        ("prefetch", prefetch(8).chunk_size(8).prefetch_num(2)),
    ] {
        let script = Script::with_object(object.clone());
        let mut file = client(script.clone())
            .open_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        let mut copied = Vec::new();
        assert_eq!(
            tokio::io::copy(&mut file, &mut copied).await.unwrap(),
            100,
            "{mode}"
        );
        assert_eq!(copied, object, "{mode}");

        file.seek(SeekFrom::Start(40)).await.unwrap();
        let mut tail = Vec::new();
        assert_eq!(
            tokio::io::copy(&mut file, &mut tail).await.unwrap(),
            60,
            "{mode}"
        );
        assert_eq!(tail, object.slice(40..), "{mode}");
        assert_eq!(file.stream_position().await.unwrap(), 100, "{mode}");
    }
}
