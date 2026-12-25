use std::future::poll_fn;
use std::io;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use bytes::{Bytes, BytesMut};
use futures_util::{TryStreamExt, poll, stream};
use http::{HeaderMap, Method, StatusCode};
use tokio::io::AsyncWriteExt;
use tokio::sync::Notify;

use super::AppendOptions;
use crate::client::Client;
use crate::config::Config;
use crate::credential::StaticCredentialsProvider;
use crate::models::AppendObjectRequest;
use crate::retry::Standard;
use crate::transport::{HttpTransport, RequestMessage, RequestOptions, ResponseMessage};
use crate::types::BoxError;
use crate::utils::calc_crc64;
use crate::{
    ByteStream, ClientError, OperationOptions, RequestBody, ResponseBody, ServiceError,
    TransportError, TransportErrorCode,
};

const BUCKET: &str = "test-bucket";
const KEY: &str = "journal.bin";
const NEXT_POSITION: &str = "x-oss-next-append-position";
const CRC64: &str = "x-oss-hash-crc64ecma";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Head,
    Append(u64),
}

struct Sent {
    op: Op,
    body: Bytes,
    headers: HeaderMap,
    read_write_timeout: Option<Duration>,
    body_is_one_shot: Option<bool>,
    body_length: Option<u64>,
}

#[derive(Clone, Copy)]
struct Head {
    object_type: &'static str,
    length: Option<u64>,
    next: Option<u64>,
    crc64: Option<u64>,
}

impl Head {
    fn appendable(data: &[u8]) -> Self {
        Self {
            object_type: "Appendable",
            length: Some(data.len() as u64),
            next: Some(data.len() as u64),
            crc64: Some(calc_crc64(0, data)),
        }
    }

    fn headers(self) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("x-oss-object-type", self.object_type.parse().unwrap());
        if let Some(length) = self.length {
            headers.insert("content-length", length.to_string().parse().unwrap());
        }
        if let Some(next) = self.next {
            headers.insert(NEXT_POSITION, next.to_string().parse().unwrap());
        }
        if let Some(crc64) = self.crc64 {
            headers.insert(CRC64, crc64.to_string().parse().unwrap());
        }
        headers
    }
}

struct LostReply {
    recovery_head: Option<Head>,
}

#[derive(Default)]
struct State {
    object: Option<Vec<u8>>,
    head_override: Option<Head>,
    head_error: Option<TransportError>,
    append_error: Option<TransportError>,
    append_crc_override: Option<u64>,
    lost_reply: Option<LostReply>,
    sent: Vec<Sent>,
}

#[derive(Default)]
struct Mock {
    state: Mutex<State>,
    first_append_gate: Option<Arc<Notify>>,
}

impl Mock {
    fn new(state: State) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(state),
            ..Self::default()
        })
    }

    fn ops(&self) -> Vec<Op> {
        self.state
            .lock()
            .unwrap()
            .sent
            .iter()
            .map(|s| s.op)
            .collect()
    }

    fn assert_appends(&self, expected: &[(u64, &[u8])]) {
        let state = self.state.lock().unwrap();
        let appends: Vec<_> = state
            .sent
            .iter()
            .filter_map(|s| match s.op {
                Op::Append(position) => Some((position, s.body.as_ref())),
                Op::Head => None,
            })
            .collect();
        assert_eq!(appends.as_slice(), expected);
    }

    fn assert_visible(&self, expected: Option<&[u8]>) {
        assert_eq!(self.state.lock().unwrap().object.as_deref(), expected);
    }
}

#[async_trait]
impl HttpTransport for Mock {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, BoxError> {
        let url = url::Url::parse(&request.uri)?;
        assert!(url.path().ends_with(KEY));
        let query = |name: &str| {
            url.query_pairs()
                .find_map(|(key, value)| (key == name).then_some(value))
        };
        let op = match (&request.method, query("append"), query("position")) {
            (&Method::HEAD, None, None) => Op::Head,
            (&Method::POST, Some(append), Some(position)) if append.is_empty() => {
                Op::Append(position.parse()?)
            }
            _ => panic!("unexpected request: {}", request.request_target()),
        };
        let mut body = BytesMut::new();
        if let Some(content) = &request.body {
            let mut stream = content.span_source();
            while let Some(chunk) = stream.try_next().await? {
                body.extend_from_slice(&chunk);
            }
            if content
                .content_length()
                .is_some_and(|len| len != body.len() as u64)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "request body length mismatch",
                )
                .into());
            }
        }
        let body = body.freeze();
        let gate = {
            let mut state = self.state.lock().unwrap();
            let gate = self.first_append_gate.as_ref().filter(|_| {
                matches!(op, Op::Append(_))
                    && !state.sent.iter().any(|s| matches!(s.op, Op::Append(_)))
            });
            state.sent.push(Sent {
                op,
                body: body.clone(),
                headers: request.headers.clone(),
                read_write_timeout: options.read_write_timeout,
                body_is_one_shot: request.body.as_ref().map(|body| body.is_one_shot()),
                body_length: request.body.as_ref().and_then(|body| body.content_length()),
            });
            gate
        };
        if let Some(gate) = gate {
            gate.notified().await;
        }

        let mut state = self.state.lock().unwrap();
        let error = match op {
            Op::Head => state.head_error.take(),
            Op::Append(_) => state.append_error.take(),
        };
        if let Some(err) = error {
            return Err(err.into());
        }
        let mut headers = HeaderMap::new();
        let (status, response) = match op {
            Op::Head => match state
                .head_override
                .take()
                .or_else(|| state.object.as_deref().map(Head::appendable))
            {
                Some(head) => {
                    headers = head.headers();
                    (StatusCode::OK, "")
                }
                None => (StatusCode::NOT_FOUND, ""),
            },
            Op::Append(position)
                if position != state.object.as_ref().map_or(0, Vec::len) as u64 =>
            {
                (
                    StatusCode::CONFLICT,
                    "<Error><Code>PositionNotEqualToLength</Code></Error>",
                )
            }
            Op::Append(_) => {
                let crc_override = state.append_crc_override.take();
                let data = state.object.get_or_insert_with(Vec::new);
                data.extend_from_slice(&body);
                headers.insert(NEXT_POSITION, data.len().into());
                let crc = crc_override.unwrap_or_else(|| calc_crc64(0, data));
                headers.insert(CRC64, crc.to_string().parse().unwrap());
                if let Some(lost_reply) = state.lost_reply.take() {
                    state.head_override = lost_reply.recovery_head;
                    return Err(TransportError::new(
                        TransportErrorCode::Timeout,
                        "scripted lost append response",
                    )
                    .into());
                }
                (StatusCode::OK, "")
            }
        };
        if op != Op::Head || status != StatusCode::OK {
            headers.insert("content-length", response.len().into());
        }
        Ok(ResponseMessage {
            status,
            headers,
            body: ResponseBody::Buffered(Bytes::from_static(response.as_bytes())),
            request_target: request.request_target(),
        })
    }
}

fn client(mock: Arc<Mock>) -> Client {
    Client::new(
        &Config::default()
            .with_region("cn-hangzhou")
            .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
            .with_retryer(Arc::new(Standard::default().with_max_attempts(1)))
            .with_http_transport(mock),
    )
    .unwrap()
}

#[tokio::test]
async fn internal_appender_can_borrow_the_client() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    let (_, mut appender) = super::appender::Appender::open(
        std::borrow::Cow::Borrowed(&client),
        BUCKET,
        KEY,
        &AppendOptions::default(),
    )
    .await
    .unwrap();

    assert_eq!(
        poll_fn(|cx| appender.poll_write(cx, b"data"))
            .await
            .unwrap(),
        4
    );
    poll_fn(|cx| appender.poll_flush(cx)).await.unwrap();
    assert_eq!(appender.position(), 4);
    assert_eq!(mock.ops(), [Op::Head, Op::Append(0)]);
    mock.assert_visible(Some(b"data"));
}

#[tokio::test]
async fn writes_start_immediately_and_flush_waits_for_confirmation() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        first_append_gate: Some(gate.clone()),
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut file = client.open_appendable_object(BUCKET, KEY).await.unwrap();
    assert_eq!(file.position(), 0);
    assert_eq!(file.metadata().content_length(), None);
    assert!(file.metadata().headers().is_empty());
    assert_eq!(file.write(b"").await.unwrap(), 0);
    assert_eq!(file.position(), 0);
    assert_eq!(mock.ops(), [Op::Head]);
    mock.assert_visible(None);

    let stream = ByteStream::new(stream::poll_fn(|_| {
        panic!("non-direct mode must not read the stream")
    }));
    assert_eq!(
        file.write_stream(RequestBody::from_stream(stream, Some(1)))
            .await
            .unwrap_err()
            .kind(),
        io::ErrorKind::Unsupported
    );
    assert_eq!(mock.ops(), [Op::Head]);

    assert_eq!(file.write_bytes(b"ab").await.unwrap(), 2);
    assert_eq!(mock.ops(), [Op::Head, Op::Append(0)]);
    assert_eq!(file.position(), 0);
    mock.assert_visible(None);

    {
        let mut write = pin!(file.write(b"cancelled"));
        assert!(poll!(write.as_mut()).is_pending());
    }
    {
        let mut flush = pin!(file.flush());
        assert!(poll!(flush.as_mut()).is_pending());
    }
    mock.assert_appends(&[(0, b"ab")]);
    gate.notify_one();
    file.flush().await.unwrap();
    assert_eq!(file.position(), 2);
    mock.assert_visible(Some(b"ab"));

    file.write_all(b"cd").await.unwrap();
    file.write_all(b"efghi").await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), 9);
    assert_eq!(file.metadata().content_length(), None);
    assert!(file.metadata().headers().is_empty());
    mock.assert_visible(Some(b"abcdefghi"));
    assert_eq!(file.write(b"").await.unwrap(), 0);
    drop(file);

    let mut reopened = client.open_appendable_object(BUCKET, KEY).await.unwrap();
    assert_eq!(reopened.position(), 9);
    assert_eq!(reopened.metadata().content_length(), Some(9));
    assert_eq!(reopened.metadata().headers().get(NEXT_POSITION), Some("9"));
    assert_eq!(
        tokio::io::copy(&mut &b"!"[..], &mut reopened)
            .await
            .unwrap(),
        1
    );
    assert_eq!(reopened.position(), 10);
    assert_eq!(reopened.metadata().content_length(), Some(9));
    assert_eq!(reopened.metadata().headers().get(NEXT_POSITION), Some("9"));
    assert_eq!(
        mock.ops(),
        [
            Op::Head,
            Op::Append(0),
            Op::Append(2),
            Op::Append(4),
            Op::Head,
            Op::Append(9)
        ]
    );
    mock.assert_appends(&[(0, b"ab"), (2, b"cd"), (4, b"efghi"), (9, b"!")]);
    mock.assert_visible(Some(b"abcdefghi!"));
}

#[tokio::test]
async fn consecutive_writes_wait_for_the_previous_append_response_without_flush() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        first_append_gate: Some(gate.clone()),
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut file = client.open_appendable_object(BUCKET, KEY).await.unwrap();

    assert_eq!(file.write(b"first").await.unwrap(), 5);
    assert_eq!(file.position(), 0);
    {
        let mut second = pin!(file.write(b"next"));
        assert!(poll!(second.as_mut()).is_pending());
        assert_eq!(mock.ops(), [Op::Head, Op::Append(0)]);

        gate.notify_one();
        assert_eq!(second.await.unwrap(), 4);
    }
    file.flush().await.unwrap();

    assert_eq!(mock.ops(), [Op::Head, Op::Append(0), Op::Append(5)]);
    mock.assert_appends(&[(0, b"first"), (5, b"next")]);
    mock.assert_visible(Some(b"firstnext"));
    assert_eq!(file.position(), 9);
}

#[tokio::test]
async fn second_write_returns_the_previous_append_error_without_sending_the_next_append() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        first_append_gate: Some(gate.clone()),
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut file = client.open_appendable_object(BUCKET, KEY).await.unwrap();

    assert_eq!(file.write(b"first").await.unwrap(), 5);
    let err = {
        let mut second = pin!(file.write(b"next"));
        assert!(poll!(second.as_mut()).is_pending());
        assert_eq!(mock.ops(), [Op::Head, Op::Append(0)]);

        mock.state.lock().unwrap().object = Some(b"other!".to_vec());
        gate.notify_one();
        second.await.unwrap_err()
    };

    let service_err = err
        .get_ref()
        .unwrap()
        .downcast_ref::<ServiceError>()
        .unwrap();
    assert_eq!(service_err.status_code(), 409);
    assert_eq!(service_err.error_code(), "PositionNotEqualToLength");
    assert_eq!(mock.ops(), [Op::Head, Op::Append(0), Op::Head]);
    mock.assert_appends(&[(0, b"first")]);
    mock.assert_visible(Some(b"other!"));
    assert_eq!(file.position(), 0);
}

#[tokio::test]
async fn direct_writes_confirm_each_append_and_preserve_body_metadata() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        first_append_gate: Some(gate.clone()),
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &AppendOptions::default().direct(true))
        .await
        .unwrap();

    assert_eq!(file.write_bytes(b"").await.unwrap(), 0);
    assert_eq!(mock.ops(), [Op::Head]);

    {
        let mut write = pin!(file.write_bytes(b"ab"));
        assert!(poll!(write.as_mut()).is_pending());
        mock.assert_appends(&[(0, b"ab")]);
        mock.assert_visible(None);
        gate.notify_one();
        assert_eq!(write.await.unwrap(), 2);
    }
    assert_eq!(file.position(), 2);

    let stream = ByteStream::new(stream::iter(
        [b"c", b"d"].map(|chunk| Ok(Bytes::from_static(chunk))),
    ));
    assert_eq!(
        file.write_stream(RequestBody::from_stream(stream, Some(2)))
            .await
            .unwrap(),
        2
    );
    assert_eq!(file.position(), 4);
    assert_eq!(
        file.write_stream(RequestBody::from_bytes(&b"e"[..]))
            .await
            .unwrap(),
        1
    );
    assert_eq!(file.position(), 5);
    assert_eq!(
        mock.ops(),
        [Op::Head, Op::Append(0), Op::Append(2), Op::Append(4)]
    );
    mock.assert_appends(&[(0, b"ab"), (2, b"cd"), (4, b"e")]);
    mock.assert_visible(Some(b"abcde"));
    let state = mock.state.lock().unwrap();
    assert_eq!(state.sent[2].body_length, Some(2));
    assert_eq!(state.sent[2].body_is_one_shot, Some(true));
    assert_eq!(state.sent[3].body_length, Some(1));
    assert_eq!(state.sent[3].body_is_one_shot, Some(false));
}

#[tokio::test]
async fn direct_stream_without_a_known_length_uses_the_confirmed_position() {
    let mock = Mock::new(State {
        object: Some(b"base".to_vec()),
        ..State::default()
    });
    let client = client(mock.clone());
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &AppendOptions::default().direct(true))
        .await
        .unwrap();
    let stream = ByteStream::new(stream::iter([Ok(Bytes::from_static(b"tail"))]));

    let written: usize = file
        .write_stream(RequestBody::from_stream(stream, None))
        .await
        .unwrap();
    assert_eq!(written, 4);
    assert_eq!(file.position(), 8);
    assert_eq!(file.write_bytes(b"!").await.unwrap(), 1);
    assert_eq!(file.position(), 9);
    assert_eq!(mock.ops(), [Op::Head, Op::Append(4), Op::Append(8)]);
    mock.assert_visible(Some(b"basetail!"));
    let state = mock.state.lock().unwrap();
    assert_eq!(state.sent[1].body_length, None);
    assert!(!state.sent[1].headers.contains_key("content-length"));
}

#[tokio::test]
async fn direct_mode_rejects_tokio_and_futures_async_write() {
    use futures_util::io::AsyncWriteExt as FuturesWrite;

    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &AppendOptions::default().direct(true))
        .await
        .unwrap();
    let bufs = [io::IoSlice::new(b"data")];

    for result in [
        AsyncWriteExt::write(&mut file, b"data").await,
        FuturesWrite::write(&mut file, b"data").await,
        poll_fn(|cx| tokio::io::AsyncWrite::poll_write_vectored(Pin::new(&mut file), cx, &bufs))
            .await,
        poll_fn(|cx| {
            futures_util::io::AsyncWrite::poll_write_vectored(Pin::new(&mut file), cx, &bufs)
        })
        .await,
    ] {
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Unsupported);
    }
    for result in [
        AsyncWriteExt::flush(&mut file).await,
        file.shutdown().await,
        FuturesWrite::flush(&mut file).await,
        FuturesWrite::close(&mut file).await,
    ] {
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::Unsupported);
    }
    assert_eq!(file.position(), 0);
    assert_eq!(mock.ops(), [Op::Head]);
    assert_eq!(file.write_bytes(b"data").await.unwrap(), 4);
    assert_eq!(file.position(), 4);
    mock.assert_appends(&[(0, b"data")]);
}

#[tokio::test]
async fn a_short_direct_stream_does_not_advance_the_confirmed_position() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &AppendOptions::default().direct(true))
        .await
        .unwrap();
    let stream = ByteStream::new(stream::iter([Ok(Bytes::from_static(b"a"))]));

    assert!(
        file.write_stream(RequestBody::from_stream(stream, Some(2)))
            .await
            .is_err()
    );
    assert_eq!(file.position(), 0);
    mock.assert_visible(None);
    assert_eq!(file.write_bytes(b"next").await.unwrap(), 4);
    assert_eq!(file.position(), 4);
    mock.assert_appends(&[(0, b"next")]);
}

#[tokio::test]
async fn cancelling_a_direct_write_before_commit_leaves_the_confirmed_position_unchanged() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        first_append_gate: Some(gate.clone()),
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &AppendOptions::default().direct(true))
        .await
        .unwrap();
    {
        let mut write = pin!(file.write_bytes(b"ab"));
        assert!(poll!(write.as_mut()).is_pending());
        mock.assert_appends(&[(0, b"ab")]);
    }
    assert_eq!(file.position(), 0);
    mock.assert_visible(None);
    assert_eq!(file.write_bytes(b"next").await.unwrap(), 4);
    assert_eq!(file.position(), 4);
    assert_eq!(mock.ops(), [Op::Head, Op::Append(0), Op::Append(0)]);
    mock.assert_visible(Some(b"next"));
}

#[tokio::test]
async fn futures_close_waits_for_the_append_and_rejects_further_writes() {
    use futures_util::io::AsyncWriteExt as FuturesWrite;

    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        first_append_gate: Some(gate.clone()),
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut file = client.open_appendable_object(BUCKET, KEY).await.unwrap();
    FuturesWrite::write_all(&mut file, b"data").await.unwrap();
    {
        let mut close = pin!(FuturesWrite::close(&mut file));
        assert!(poll!(close.as_mut()).is_pending());
    }
    assert_eq!(file.position(), 0);
    gate.notify_one();
    FuturesWrite::close(&mut file).await.unwrap();
    file.shutdown().await.unwrap();
    assert_eq!(file.position(), 4);
    assert_eq!(
        FuturesWrite::write(&mut file, b"late")
            .await
            .unwrap_err()
            .kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(mock.ops(), [Op::Head, Op::Append(0)]);
    mock.assert_visible(Some(b"data"));
}

#[tokio::test]
async fn opening_a_normal_object_is_rejected() {
    let mock = Mock::new(State {
        head_override: Some(Head {
            object_type: "Normal",
            ..Head::appendable(b"original")
        }),
        ..State::default()
    });
    let client = client(mock.clone());
    let err = client
        .open_appendable_object(BUCKET, KEY)
        .await
        .unwrap_err();
    assert_eq!(
        err.downcast::<io::Error>().unwrap().kind(),
        io::ErrorKind::Unsupported
    );
    assert_eq!(mock.ops(), [Op::Head]);
}

#[tokio::test]
async fn invalid_append_target_returns_invalid_input_without_a_request() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    for (bucket, key) in [("", KEY), (BUCKET, "")] {
        let err = client
            .open_appendable_object(bucket, key)
            .await
            .unwrap_err();
        assert_eq!(
            err.downcast::<io::Error>().unwrap().kind(),
            io::ErrorKind::InvalidInput
        );
    }
    assert!(mock.ops().is_empty());
}

#[tokio::test]
async fn opening_preserves_the_head_timeout_as_an_error_source() {
    let mock = Mock::new(State {
        head_error: Some(TransportError::new(
            TransportErrorCode::Timeout,
            "scripted HEAD timeout",
        )),
        ..State::default()
    });
    let client = client(mock.clone());
    let err = client
        .open_appendable_object(BUCKET, KEY)
        .await
        .unwrap_err();
    let err = err.downcast::<io::Error>().unwrap();
    assert_eq!(err.kind(), io::ErrorKind::TimedOut);
    let transport_err = err
        .get_ref()
        .unwrap()
        .downcast_ref::<TransportError>()
        .unwrap();
    assert_eq!(transport_err.code(), TransportErrorCode::Timeout);
    assert_eq!(mock.ops(), [Op::Head]);
}

#[tokio::test]
async fn opening_an_appendable_object_requires_a_valid_next_append_position() {
    for (name, next) in [
        ("missing position", None),
        ("position out of range", Some(u64::MAX)),
    ] {
        let mock = Mock::new(State {
            head_override: Some(Head {
                next,
                ..Head::appendable(b"base")
            }),
            ..State::default()
        });
        let client = client(mock.clone());
        let err = client
            .open_appendable_object(BUCKET, KEY)
            .await
            .unwrap_err();
        assert_eq!(
            err.downcast::<io::Error>().unwrap().kind(),
            io::ErrorKind::InvalidData,
            "{name}"
        );
        assert_eq!(mock.ops(), [Op::Head], "{name}");
    }
}

#[tokio::test]
async fn opening_an_appendable_object_uses_content_length_only_for_metadata() {
    for (length, metadata_length) in [(Some(9), Some(9)), (None, None), (Some(u64::MAX), None)] {
        let mock = Mock::new(State {
            head_override: Some(Head {
                length,
                ..Head::appendable(b"base")
            }),
            ..State::default()
        });
        let client = client(mock.clone());
        let file = client.open_appendable_object(BUCKET, KEY).await.unwrap();
        assert_eq!(file.position(), 4_u64);
        assert_eq!(file.metadata().content_length(), metadata_length);
        assert_eq!(mock.ops(), [Op::Head]);
    }
}

#[tokio::test]
async fn requester_pays_and_timeout_follow_all_requests_but_attributes_only_create() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    let mut template = AppendObjectRequest::default()
        .with_bucket("other-bucket")
        .with_key("other-key")
        .with_position(99)
        .with_init_hash_crc64(99)
        .with_body(crate::RequestBody::from_string("ignored"))
        .with_content_length(99)
        .with_content_md5("ignored")
        .with_content_type("application/custom")
        .with_object_acl("private");
    template.set_header("CoNtEnT-Md5", "ignored-header");
    template.set_header("CoNtEnT-LeNgTh", "99");
    template.set_header("X-Trace-Id", "create");
    template.set_header("X-Oss-Request-Payer", "requester");
    template.metadata.insert("owner".into(), "sample".into());
    let timeout = Duration::from_secs(7);
    let options = AppendOptions::default()
        .create_parameter(template)
        .operation_options(OperationOptions::default().with_read_write_timeout(timeout));
    let template = options.create_parameter.as_ref().unwrap();
    assert!(template.bucket.is_none());
    assert!(template.key.is_none());
    assert!(template.position.is_none());
    assert!(template.body.is_none());
    assert!(template.content_length.is_none());
    assert!(template.content_md5.is_none());
    assert!(template.init_hash_crc64.is_none());

    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(file.position(), 0);
    file.write_all(b"one").await.unwrap();
    file.write_all(b"two").await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), 6);
    drop(file);

    let mut reopened = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(reopened.position(), 6);
    reopened.write_all(b"three").await.unwrap();
    reopened.flush().await.unwrap();
    assert_eq!(reopened.position(), 11);
    assert_eq!(
        mock.ops(),
        [
            Op::Head,
            Op::Append(0),
            Op::Append(3),
            Op::Head,
            Op::Append(6)
        ]
    );
    mock.assert_appends(&[(0, b"one"), (3, b"two"), (6, b"three")]);
    mock.assert_visible(Some(b"onetwothree"));
    let state = mock.state.lock().unwrap();
    for request in &state.sent {
        let headers = &request.headers;
        assert_eq!(headers["x-oss-request-payer"], "requester");
        assert!(!headers.contains_key("content-md5"));
        assert!(!headers.contains_key("content-length"));
        assert_eq!(request.read_write_timeout, Some(timeout));
        if request.op == Op::Head {
            assert_eq!(headers["accept-encoding"], "identity");
        }
        if request.op == Op::Append(0) {
            assert_eq!(headers["x-trace-id"], "create");
            assert_eq!(request.body_length, Some(3));
            assert_eq!(headers["content-type"], "application/custom");
            assert_eq!(headers["x-oss-object-acl"], "private");
            assert_eq!(headers["x-oss-meta-owner"], "sample");
        } else {
            assert!(!headers.contains_key("x-trace-id"));
            assert!(
                headers
                    .get("content-type")
                    .is_none_or(|value| value != "application/custom")
            );
            assert!(!headers.contains_key("x-oss-object-acl"));
            assert!(!headers.contains_key("x-oss-meta-owner"));
        }
    }
}

#[tokio::test]
async fn append_uses_the_configured_retry_policy_for_replayable_bodies_only() {
    for one_shot in [false, true] {
        let mock = Mock::new(State {
            append_error: Some(TransportError::new(
                TransportErrorCode::Timeout,
                "scripted timeout before append",
            )),
            ..State::default()
        });
        let client = client(mock.clone());
        let options = AppendOptions::default()
            .direct(true)
            .operation_options(OperationOptions::default().with_retry_max_attempts(2));
        let mut file = client
            .open_appendable_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        let body = if one_shot {
            let stream = ByteStream::new(stream::iter([Ok(Bytes::from_static(b"tail"))]));
            RequestBody::from_stream(stream, Some(4))
        } else {
            RequestBody::from_bytes(&b"tail"[..])
        };

        let result = file.write_stream(body).await;
        if one_shot {
            assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
            assert_eq!(file.position(), 0);
            assert_eq!(mock.ops(), [Op::Head, Op::Append(0)]);
            mock.assert_visible(None);
        } else {
            assert_eq!(result.unwrap(), 4);
            assert_eq!(file.position(), 4);
            assert_eq!(mock.ops(), [Op::Head, Op::Append(0), Op::Append(0)]);
            mock.assert_appends(&[(0, b"tail"), (0, b"tail")]);
            mock.assert_visible(Some(b"tail"));
        }
    }
}

#[tokio::test]
async fn a_position_conflict_with_the_same_end_recovers_and_uses_head_crc() {
    let mock = Mock::new(State {
        object: Some(b"base".to_vec()),
        ..State::default()
    });
    let client = client(mock.clone());
    let options = AppendOptions::default()
        .operation_options(OperationOptions::default().with_retry_max_attempts(3));
    let mut winner = client.open_appendable_object(BUCKET, KEY).await.unwrap();
    let mut stale = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(winner.position(), 4);
    assert_eq!(stale.position(), 4);
    winner.write_all(b"good").await.unwrap();
    winner.flush().await.unwrap();
    assert_eq!(winner.position(), 8);

    stale.write_all(b"bad!").await.unwrap();
    stale.flush().await.unwrap();
    assert_eq!(stale.position(), 8);
    mock.assert_visible(Some(b"basegood"));

    let expected_crc = calc_crc64(0, b"basegoodlate");
    let wrong_crc = expected_crc ^ 1;
    mock.state.lock().unwrap().append_crc_override = Some(wrong_crc);
    let err = async {
        stale.write_all(b"late").await?;
        stale.flush().await
    }
    .await
    .unwrap_err();
    let err = err
        .get_ref()
        .unwrap()
        .downcast_ref::<ClientError>()
        .unwrap();
    assert_eq!(err.code(), "CRCInconsistent");
    assert_eq!(
        err.message(),
        format!("crc is inconsistent, client {expected_crc}, server {wrong_crc}")
    );
    assert_eq!(stale.position(), 8);
    assert_eq!(
        mock.ops(),
        [
            Op::Head,
            Op::Head,
            Op::Append(4),
            Op::Append(4),
            Op::Head,
            Op::Append(8),
        ]
    );
    mock.assert_appends(&[(4, b"good"), (4, b"bad!"), (8, b"late")]);
    mock.assert_visible(Some(b"basegoodlate"));
}

#[tokio::test]
async fn position_conflict_after_a_lost_response_recovers_when_position_matches() {
    let mock = Mock::new(State {
        object: Some(b"base".to_vec()),
        lost_reply: Some(LostReply {
            recovery_head: None,
        }),
        ..State::default()
    });
    let client = client(mock.clone());
    let timeout = Duration::from_secs(7);
    let mut template = AppendObjectRequest::default();
    template.set_header("X-Oss-Request-Payer", "requester");
    let options = AppendOptions::default()
        .create_parameter(template)
        .operation_options(
            OperationOptions::default()
                .with_retry_max_attempts(2)
                .with_read_write_timeout(timeout),
        );
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(file.position(), 4);
    file.write_all(b"tail").await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), 8);
    assert_eq!(file.metadata().content_length(), Some(4));
    assert_eq!(file.metadata().headers().get(NEXT_POSITION), Some("4"));
    mock.assert_visible(Some(b"basetail"));
    assert_eq!(
        mock.ops(),
        [Op::Head, Op::Append(4), Op::Append(4), Op::Head]
    );
    {
        let state = mock.state.lock().unwrap();
        let recovery = &state.sent[3];
        assert_eq!(recovery.headers["x-oss-request-payer"], "requester");
        assert_eq!(recovery.read_write_timeout, Some(timeout));
    }
    file.write_all(b"!").await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), 9);
    assert_eq!(
        mock.ops(),
        [
            Op::Head,
            Op::Append(4),
            Op::Append(4),
            Op::Head,
            Op::Append(8)
        ]
    );
    mock.assert_appends(&[(4, b"tail"), (4, b"tail"), (8, b"!")]);
    mock.assert_visible(Some(b"basetail!"));
}

#[tokio::test]
async fn position_conflict_with_a_different_head_position_is_terminal() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        state: Mutex::new(State {
            object: Some(b"base".to_vec()),
            lost_reply: Some(LostReply {
                recovery_head: Some(Head {
                    next: Some(9),
                    ..Head::appendable(b"basetail")
                }),
            }),
            ..State::default()
        }),
        first_append_gate: Some(gate.clone()),
    });
    let client = client(mock.clone());
    let options = AppendOptions::default()
        .operation_options(OperationOptions::default().with_retry_max_attempts(2));
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(file.position(), 4);
    file.write_all(b"tail").await.unwrap();
    gate.notify_one();
    let err = file.flush().await.unwrap_err();
    let service_err = err
        .get_ref()
        .unwrap()
        .downcast_ref::<ServiceError>()
        .unwrap();
    assert_eq!(service_err.error_code(), "PositionNotEqualToLength");
    assert_eq!(file.position(), 4);
    assert_eq!(
        file.write(b"late").await.unwrap_err().kind(),
        io::ErrorKind::BrokenPipe
    );
    assert_eq!(
        mock.ops(),
        [Op::Head, Op::Append(4), Op::Append(4), Op::Head]
    );
    mock.assert_appends(&[(4, b"tail"), (4, b"tail")]);
    mock.assert_visible(Some(b"basetail"));
}

#[tokio::test]
async fn position_conflict_for_a_stream_requires_a_known_end_but_not_head_crc() {
    for len in [Some(4), None] {
        let mock = Mock::new(State {
            object: Some(b"base".to_vec()),
            ..State::default()
        });
        let client = client(mock.clone());
        let options = AppendOptions::default().direct(true);
        let mut file = client
            .open_appendable_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        {
            let mut state = mock.state.lock().unwrap();
            state.object = Some(b"baseelse".to_vec());
            state.head_override = Some(Head {
                crc64: None,
                ..Head::appendable(b"baseelse")
            });
        }
        let stream = ByteStream::new(stream::iter([Ok(Bytes::from_static(b"tail"))]));
        let result = file
            .write_stream(RequestBody::from_stream(stream, len))
            .await;
        if len.is_some() {
            assert_eq!(result.unwrap(), 4);
            assert_eq!(file.position(), 8);
            assert_eq!(mock.ops(), [Op::Head, Op::Append(4), Op::Head]);
        } else {
            let err = result.unwrap_err();
            let service_err = err
                .get_ref()
                .unwrap()
                .downcast_ref::<ServiceError>()
                .unwrap();
            assert_eq!(service_err.error_code(), "PositionNotEqualToLength");
            assert_eq!(file.position(), 4);
            assert_eq!(mock.ops(), [Op::Head, Op::Append(4)]);
        }
        mock.assert_visible(Some(b"baseelse"));
    }
}

#[tokio::test]
async fn append_timeout_is_returned_without_sending_a_head_request() {
    let mock = Mock::new(State {
        object: Some(b"base".to_vec()),
        lost_reply: Some(LostReply {
            recovery_head: None,
        }),
        ..State::default()
    });
    let client = client(mock.clone());
    let options = AppendOptions::default().direct(true);
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();

    let err = file.write_bytes(b"tail").await.unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::TimedOut);
    let transport_err = err
        .get_ref()
        .unwrap()
        .downcast_ref::<TransportError>()
        .unwrap();
    assert_eq!(transport_err.code(), TransportErrorCode::Timeout);
    assert_eq!(file.position(), 4);
    assert_eq!(mock.ops(), [Op::Head, Op::Append(4)]);
    mock.assert_visible(Some(b"basetail"));
}

#[tokio::test]
async fn dropping_a_writer_does_not_finish_the_in_flight_append() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        state: Mutex::new(State {
            object: Some(b"base".to_vec()),
            ..State::default()
        }),
        first_append_gate: Some(gate.clone()),
    });
    let client = client(mock.clone());
    let mut file = client.open_appendable_object(BUCKET, KEY).await.unwrap();
    assert_eq!(file.position(), 4);
    assert_eq!(file.write(b"once").await.unwrap(), 4);
    assert_eq!(file.position(), 4);
    assert_eq!(mock.ops(), [Op::Head, Op::Append(4)]);
    drop(file);

    gate.notify_one();
    tokio::task::yield_now().await;
    mock.assert_visible(Some(b"base"));

    let mut reopened = client.open_appendable_object(BUCKET, KEY).await.unwrap();
    assert_eq!(reopened.position(), 4);
    reopened.write_all(b"fresh").await.unwrap();
    reopened.shutdown().await.unwrap();
    assert_eq!(reopened.position(), 9);
    assert_eq!(
        mock.ops(),
        [Op::Head, Op::Append(4), Op::Head, Op::Append(4)]
    );
    mock.assert_appends(&[(4, b"once"), (4, b"fresh")]);
    mock.assert_visible(Some(b"basefresh"));
}

#[tokio::test]
async fn the_first_append_after_reopen_continues_the_crc64_from_head() {
    let mock = Mock::new(State {
        object: Some(b"base".to_vec()),
        append_crc_override: Some(calc_crc64(0, b"base")),
        ..State::default()
    });
    let client = client(mock.clone());
    let options = AppendOptions::default().direct(true);
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(file.position(), 4);

    let err = file.write_bytes(b"tail").await.unwrap_err();
    let err = err
        .get_ref()
        .unwrap()
        .downcast_ref::<ClientError>()
        .unwrap();
    assert_eq!(err.code(), "CRCInconsistent");
    assert_eq!(
        err.message(),
        format!(
            "crc is inconsistent, client {}, server {}",
            calc_crc64(0, b"basetail"),
            calc_crc64(0, b"base")
        )
    );
    assert_eq!(file.position(), 4);
    mock.assert_appends(&[(4, b"tail")]);
}

#[tokio::test]
async fn a_missing_head_crc64_leaves_the_append_unchecked() {
    let mock = Mock::new(State {
        object: Some(b"base".to_vec()),
        head_override: Some(Head {
            crc64: None,
            ..Head::appendable(b"base")
        }),
        append_crc_override: Some(42),
        ..State::default()
    });
    let client = client(mock.clone());
    let options = AppendOptions::default().direct(true);
    let mut file = client
        .open_appendable_object_with_options(BUCKET, KEY, &options)
        .await
        .unwrap();
    assert_eq!(file.position(), 4);

    assert_eq!(file.write_bytes(b"tail").await.unwrap(), 4);
    assert_eq!(file.position(), 8);
    mock.assert_appends(&[(4, b"tail")]);
    mock.assert_visible(Some(b"basetail"));
}

#[tokio::test]
async fn an_append_past_the_position_limit_is_rejected_before_the_request() {
    for direct in [false, true] {
        let mock = Mock::new(State {
            head_override: Some(Head {
                next: Some(i64::MAX as u64 - 1),
                ..Head::appendable(b"base")
            }),
            ..State::default()
        });
        let client = client(mock.clone());
        let options = AppendOptions::default().direct(direct);
        let mut file = client
            .open_appendable_object_with_options(BUCKET, KEY, &options)
            .await
            .unwrap();
        assert_eq!(file.position(), i64::MAX as u64 - 1);

        let err = if direct {
            file.write_bytes(b"tail").await
        } else {
            tokio::io::AsyncWriteExt::write(&mut file, b"tail").await
        }
        .unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput, "direct {direct}");
        assert_eq!(file.position(), i64::MAX as u64 - 1, "direct {direct}");
        assert_eq!(mock.ops(), [Op::Head], "direct {direct}");
    }
}
