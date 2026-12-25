use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use bytes::{Bytes, BytesMut};
use futures_util::{FutureExt, TryStreamExt, poll};
use http::{HeaderMap, Method, StatusCode};
use tokio::io::AsyncWriteExt;
use tokio::sync::Notify;

use super::{CreateOptions, WriteCheckpoint, WriteOnlyFile};
use crate::ResponseBody;
use crate::client::Client;
use crate::config::Config;
use crate::credential::StaticCredentialsProvider;
use crate::models::PutObjectRequest;
use crate::retry::Standard;
use crate::transport::{HttpTransport, RequestMessage, RequestOptions, ResponseMessage};
use crate::types::BoxError;
use crate::{OperationOptions, RequestBody, TransportError, TransportErrorCode};

const BUCKET: &str = "test-bucket";
const KEY: &str = "archive.bin";
const PART_SIZE: usize = 100 * 1024;
const UPLOAD_ID: &str = "upload-1";
const INIT_XML: &str = "<InitiateMultipartUploadResult><Bucket>test-bucket</Bucket>\
    <Key>archive.bin</Key><UploadId>upload-1</UploadId></InitiateMultipartUploadResult>";
const COMPLETE_XML: &str = "<CompleteMultipartUploadResult><Bucket>test-bucket</Bucket>\
    <Key>archive.bin</Key><ETag>\"object\"</ETag></CompleteMultipartUploadResult>";
const ERROR_XML: &str = "<Error><Code>InternalError</Code>\
    <Message>scripted upload failure</Message></Error>";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Put,
    Initiate,
    Part(i32),
    Complete,
    Abort,
    List(i32),
    Head,
}

#[derive(Clone, Copy)]
enum CompleteFailure {
    TimeoutThenNoSuchUpload,
    NoSuchUpload,
}

struct Sent {
    op: Op,
    body: Bytes,
    headers: HeaderMap,
    read_write_timeout: Option<Duration>,
}

#[derive(Default)]
struct Mock {
    sent: Mutex<Vec<Sent>>,
    requested: Notify,
    // Gate only the first request for each specified operation.
    gates: Vec<(Op, Arc<Notify>)>,
    fail: Option<Op>,
    complete_failure: Option<CompleteFailure>,
    head_object: Option<(usize, Option<u64>)>,
    list_pages: Vec<(i32, String)>,
    return_part_crc64: bool,
}

impl Mock {
    fn ops(&self) -> Vec<Op> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|sent| sent.op)
            .collect()
    }

    async fn wait_for(&self, reached: impl Fn(&[Op]) -> bool) {
        bounded(async {
            while !reached(&self.ops()) {
                self.requested.notified().await;
            }
        })
        .await;
    }

    fn assert_bodies(&self, op: Op, expected: &[&[u8]]) {
        let sent = self.sent.lock().unwrap();
        let mut requests = sent.iter().filter(|sent| sent.op == op);
        for body in expected {
            let got = &requests.next().expect("missing request").body;
            assert_eq!(got.len(), body.len(), "wrong length for {op:?}");
            assert!(got.as_ref() == *body, "wrong body for {op:?}");
        }
        assert!(requests.next().is_none(), "extra request for {op:?}");
    }

    fn assert_manifest(&self, expected: &[i32]) {
        #[derive(serde::Deserialize)]
        struct Manifest {
            #[serde(rename = "Part")]
            parts: Vec<crate::models::Part>,
        }

        let sent = self.sent.lock().unwrap();
        let complete = sent.last().expect("missing completion request");
        assert_eq!(complete.op, Op::Complete);
        let manifest: Manifest = quick_xml::de::from_reader(complete.body.as_ref()).unwrap();
        assert_eq!(manifest.parts.len(), expected.len());
        for (part, &number) in manifest.parts.iter().zip(expected) {
            let latest = sent
                .iter()
                .rposition(|sent| sent.op == Op::Part(number))
                .unwrap();
            assert_eq!(part.part_number, Some(number));
            assert_eq!(part.etag.as_deref(), Some(etag(latest).as_str()));
        }
    }
}

fn etag(index: usize) -> String {
    format!("\"{index:032X}\"")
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
        assert!(query("template-query").is_none());
        let upload_id = query("uploadId");
        if let Some(id) = upload_id.as_deref() {
            assert_eq!(id, UPLOAD_ID);
        }
        let op = match (&request.method, upload_id.is_some(), query("partNumber")) {
            (&Method::PUT, false, None) => Op::Put,
            (&Method::POST, false, None) if query("uploads").is_some() => Op::Initiate,
            (&Method::PUT, true, Some(number)) => Op::Part(number.parse()?),
            (&Method::POST, true, None) => Op::Complete,
            (&Method::DELETE, true, None) => Op::Abort,
            (&Method::HEAD, false, None) => Op::Head,
            (&Method::GET, true, None) => {
                Op::List(query("part-number-marker").map_or(Ok(0), |value| value.parse())?)
            }
            _ => panic!("unexpected request: {}", request.request_target()),
        };
        let mut body = BytesMut::new();
        if let Some(content) = &request.body {
            let mut stream = content.span_source();
            while let Some(chunk) = stream.try_next().await? {
                body.extend_from_slice(&chunk);
            }
        }
        let crc64 = (self.return_part_crc64 && matches!(op, Op::Part(_)))
            .then(|| crate::utils::calc_crc64(0, &body));
        let (index, first) = {
            let mut sent = self.sent.lock().unwrap();
            let first = !sent.iter().any(|sent| sent.op == op);
            let index = sent.len();
            sent.push(Sent {
                op,
                body: body.freeze(),
                headers: request.headers.clone(),
                read_write_timeout: options.read_write_timeout,
            });
            (index, first)
        };
        self.requested.notify_one();
        if first {
            if let Some((_, gate)) = self.gates.iter().find(|(gated, _)| *gated == op) {
                gate.notified().await;
            }
        }
        let (status, response) = if op == Op::Complete && self.complete_failure.is_some() {
            if first
                && matches!(
                    self.complete_failure,
                    Some(CompleteFailure::TimeoutThenNoSuchUpload)
                )
            {
                return Err(TransportError::new(
                    TransportErrorCode::Timeout,
                    "scripted lost Complete response",
                )
                .into());
            }
            (
                StatusCode::NOT_FOUND,
                "<Error><Code>NoSuchUpload</Code></Error>",
            )
        } else if self.fail == Some(op) {
            if matches!(op, Op::List(_)) {
                (
                    StatusCode::NOT_FOUND,
                    "<Error><Code>NoSuchUpload</Code></Error>",
                )
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, ERROR_XML)
            }
        } else {
            match op {
                Op::Initiate => (StatusCode::OK, INIT_XML),
                Op::Complete => (StatusCode::OK, COMPLETE_XML),
                Op::Abort => (StatusCode::NO_CONTENT, ""),
                Op::Put | Op::Part(_) => (StatusCode::OK, ""),
                Op::Head if self.head_object.is_some() => (StatusCode::OK, ""),
                Op::Head => (StatusCode::NOT_FOUND, ""),
                Op::List(marker) => (
                    StatusCode::OK,
                    self.list_pages
                        .iter()
                        .find(|(start, _)| *start == marker)
                        .expect("unexpected ListParts marker")
                        .1
                        .as_str(),
                ),
            }
        };
        let mut headers = HeaderMap::new();
        headers.insert("content-length", response.len().into());
        if let (Op::Head, Some((size, crc64))) = (op, self.head_object) {
            headers.insert("content-length", size.into());
            if let Some(crc64) = crc64 {
                headers.insert("x-oss-hash-crc64ecma", crc64.to_string().parse().unwrap());
            }
        }
        if status.is_success() && matches!(op, Op::Put | Op::Part(_)) {
            headers.insert("etag", etag(index).parse().unwrap());
            if let Some(crc64) = crc64 {
                headers.insert("x-oss-hash-crc64ecma", crc64.to_string().parse().unwrap());
            }
        }
        Ok(ResponseMessage {
            status,
            headers,
            body: ResponseBody::Buffered(Bytes::copy_from_slice(response.as_bytes())),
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

fn writer(mock: &Arc<Mock>, parallel_num: usize) -> WriteOnlyFile {
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .parallel_num(parallel_num);
    client(mock.clone())
        .create_writable_object_with_options(BUCKET, KEY, &options)
        .unwrap()
}

async fn bounded<F: Future>(future: F) -> F::Output {
    tokio::time::timeout(Duration::from_secs(5), future)
        .await
        .expect("writer made no progress")
}

async fn pending_until(
    mut future: Pin<&mut impl Future>,
    mock: &Mock,
    reached: impl Fn(&[Op]) -> bool,
) {
    assert!(poll!(future.as_mut()).is_pending());
    tokio::select! {
        biased;
        _ = mock.wait_for(reached) => {},
        _ = future => panic!("operation finished before reaching a gated request"),
    }
}

#[tokio::test]
async fn internal_writer_can_borrow_the_client() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    let options = CreateOptions::default().part_size(PART_SIZE);
    let mut writer =
        super::writer::Writer::new(std::borrow::Cow::Borrowed(&client), BUCKET, KEY, &options)
            .unwrap();
    let data = vec![0x42; PART_SIZE];
    assert_eq!(
        poll_fn(|cx| writer.poll_write(cx, &data)).await.unwrap(),
        data.len()
    );
    poll_fn(|cx| writer.poll_shutdown(cx)).await.unwrap();

    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Complete]);
    mock.assert_bodies(Op::Part(1), &[&data]);
    mock.assert_manifest(&[1]);
}

#[tokio::test]
async fn creation_and_empty_flush_are_lazy_and_shutdown_puts_once() {
    for data in [b"".as_slice(), b"small object".as_slice()] {
        let mock = Arc::new(Mock::default());
        let mut file = client(mock.clone())
            .create_writable_object(BUCKET, KEY)
            .unwrap();
        assert_eq!(file.position(), 0);
        assert!(mock.ops().is_empty());
        file.flush().await.unwrap();
        assert!(mock.ops().is_empty());

        file.write_all(data).await.unwrap();
        assert_eq!(file.position(), data.len() as u64);
        assert!(mock.ops().is_empty());
        file.shutdown().await.unwrap();
        file.shutdown().await.unwrap();
        futures_util::io::AsyncWriteExt::close(&mut file)
            .await
            .unwrap();
        assert!(file.write_all(b"late").await.is_err());
        assert_eq!(file.position(), data.len() as u64);
        assert_eq!(mock.ops(), [Op::Put]);
        mock.assert_bodies(Op::Put, &[data]);
    }
}

#[tokio::test]
async fn exactly_one_full_part_commits_through_futures_close() {
    let mock = Arc::new(Mock::default());
    let mut file = writer(&mock, 1);
    let data = vec![0x42; PART_SIZE];
    file.write_all(&data[..1]).await.unwrap();
    futures_util::io::AsyncWriteExt::write_all(&mut file, &data[1..])
        .await
        .unwrap();
    assert_eq!(file.position(), PART_SIZE as u64);
    futures_util::io::AsyncWriteExt::close(&mut file)
        .await
        .unwrap();
    file.shutdown().await.unwrap();

    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Complete]);
    mock.assert_bodies(Op::Part(1), &[&data]);
    mock.assert_manifest(&[1]);
}

#[tokio::test]
async fn a_full_part_uploads_and_advances_the_checkpoint_without_more_io() {
    let init = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Initiate, init.clone())],
        return_part_crc64: true,
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    let data = vec![0x42; PART_SIZE];
    assert_eq!(bounded(file.write(&data)).await.unwrap(), PART_SIZE);
    mock.wait_for(|ops| ops == [Op::Initiate]).await;
    assert!(file.checkpoint().is_none());
    init.notify_one();

    let checkpoint = bounded(async {
        loop {
            if let Some(checkpoint) = file
                .checkpoint()
                .filter(|checkpoint| checkpoint.offset == PART_SIZE as u64)
            {
                break checkpoint;
            }
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(checkpoint.crc64, Some(crate::utils::calc_crc64(0, &data)));
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1)]);
    mock.assert_bodies(Op::Part(1), &[&data]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_queued_full_part_starts_when_a_slot_opens_without_more_writes() {
    let first = Arc::new(Notify::new());
    let second = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Part(1), first.clone()), (Op::Part(2), second.clone())],
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    bounded(file.write_all(&vec![0x42; 2 * PART_SIZE]))
        .await
        .unwrap();
    mock.wait_for(|ops| ops.contains(&Op::Part(1))).await;
    assert_eq!(file.position(), (2 * PART_SIZE) as u64);
    assert!(poll!(pin!(file.write(b"tail"))).is_pending());
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1)]);

    first.notify_one();
    mock.wait_for(|ops| ops.contains(&Op::Part(2))).await;
    assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
    second.notify_one();
    bounded(file.shutdown()).await.unwrap();
    mock.assert_manifest(&[1, 2]);
}

#[tokio::test]
async fn caller_driven_parts_wait_for_another_writer_poll() {
    let first = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Part(1), first.clone())],
        return_part_crc64: true,
        ..Mock::default()
    });
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .parallel_num(1)
        .background_io(false);
    let mut file = client(mock.clone())
        .create_writable_object_with_options(BUCKET, KEY, &options)
        .unwrap();
    let data = vec![0x42; 2 * PART_SIZE];
    bounded(file.write_all(&data)).await.unwrap();
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1)]);
    assert_eq!(file.checkpoint().unwrap().offset, 0);

    first.notify_one();
    tokio::task::yield_now().await;
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1)]);
    assert_eq!(file.checkpoint().unwrap().offset, 0);

    bounded(file.flush()).await.unwrap();
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Part(2)]);
    let checkpoint = file.checkpoint().unwrap();
    assert_eq!(checkpoint.offset, data.len() as u64);
    assert_eq!(checkpoint.crc64, Some(crate::utils::calc_crc64(0, &data)));
    bounded(file.shutdown()).await.unwrap();
    mock.assert_manifest(&[1, 2]);
}

#[test]
fn caller_driven_parts_do_not_require_a_tokio_task() {
    use futures_util::io::AsyncWriteExt;

    let mock = Arc::new(Mock::default());
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .background_io(false);
    let mut file = client(mock.clone())
        .create_writable_object_with_options(BUCKET, KEY, &options)
        .unwrap();
    let data = vec![0x42; PART_SIZE + 1];
    AsyncWriteExt::write_all(&mut file, &data)
        .now_or_never()
        .unwrap()
        .unwrap();
    file.close().now_or_never().unwrap().unwrap();
    mock.assert_bodies(Op::Part(1), &[&data[..PART_SIZE]]);
    mock.assert_bodies(Op::Part(2), &[&data[PART_SIZE..]]);
    mock.assert_manifest(&[1, 2]);
}

#[test]
fn caller_driven_writer_can_resume_without_a_tokio_runtime() {
    let mock = Arc::new(Mock {
        list_pages: vec![(0, list_page(&[(1, PART_SIZE, 0, None)], None))],
        ..Mock::default()
    });
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: PART_SIZE as u64,
        crc64: None,
    };
    let mut file = client(mock.clone())
        .open_writable_object_with_options(
            BUCKET,
            KEY,
            &checkpoint,
            &CreateOptions::default().background_io(false),
        )
        .now_or_never()
        .unwrap()
        .unwrap();
    assert_eq!(file.position(), checkpoint.offset);
    file.shutdown().now_or_never().unwrap().unwrap();
    assert_eq!(mock.ops(), [Op::List(0), Op::Complete]);
    assert_eq!(file.checkpoint().unwrap().offset, checkpoint.offset);
}

#[tokio::test]
async fn foreground_initiation_failure_is_returned_on_shutdown_not_write() {
    let mock = Arc::new(Mock {
        fail: Some(Op::Initiate),
        ..Mock::default()
    });
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .background_io(false);
    let mut file = client(mock.clone())
        .create_writable_object_with_options(BUCKET, KEY, &options)
        .unwrap();
    assert_eq!(file.write(&vec![0x42; PART_SIZE]).await.unwrap(), PART_SIZE);
    assert_eq!(mock.ops(), [Op::Initiate]);

    let error = bounded(file.shutdown()).await.unwrap_err();
    assert_eq!(
        file.write(b"late").await.unwrap_err().to_string(),
        error.to_string()
    );
    assert_eq!(file.position(), PART_SIZE as u64);
    assert_eq!(mock.ops(), [Op::Initiate]);
}

#[test]
fn missing_background_runtime_fails_create_and_resume_before_any_request() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: PART_SIZE as u64,
        crc64: None,
    };
    for result in [
        client.create_writable_object(BUCKET, KEY),
        client
            .open_writable_object(BUCKET, KEY, &checkpoint)
            .now_or_never()
            .unwrap(),
    ] {
        assert_eq!(
            result.err().unwrap().to_string(),
            "background multipart uploads require a Tokio runtime"
        );
    }
    assert!(mock.ops().is_empty());
}

#[test]
fn background_writer_uses_the_runtime_captured_at_creation() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let mock = Arc::new(Mock::default());
    let mut file = {
        let _guard = runtime.enter();
        writer(&mock, 1)
    };
    assert!(mock.ops().is_empty());
    let data = vec![0x42; PART_SIZE];
    assert_eq!(
        file.write(&data).now_or_never().unwrap().unwrap(),
        PART_SIZE
    );

    runtime.block_on(async {
        mock.wait_for(|ops| ops.contains(&Op::Part(1))).await;
        bounded(file.shutdown()).await.unwrap();
    });
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Complete]);
    assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
}

#[test]
fn closed_background_queue_reports_the_enqueue_error_on_the_next_operation() {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let mock = Arc::new(Mock::default());
    let mut file = {
        let _guard = runtime.enter();
        writer(&mock, 1)
    };
    drop(runtime);

    let data = vec![0x42; PART_SIZE];
    assert_eq!(
        file.write(&data).now_or_never().unwrap().unwrap(),
        PART_SIZE
    );
    let error = file.flush().now_or_never().unwrap().unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    assert!(
        error
            .to_string()
            .contains("failed to enqueue multipart upload part")
    );
    assert_eq!(file.position(), PART_SIZE as u64);
    assert_eq!(
        file.shutdown()
            .now_or_never()
            .unwrap()
            .unwrap_err()
            .to_string(),
        error.to_string(),
    );
    assert!(mock.ops().is_empty());
}

#[tokio::test]
async fn abort_waits_for_background_initiation_without_uploading_the_buffer() {
    let init = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Initiate, init.clone())],
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    bounded(file.write_all(&vec![0x42; PART_SIZE]))
        .await
        .unwrap();
    mock.wait_for(|ops| ops.contains(&Op::Initiate)).await;

    let mut abort = pin!(file.abort());
    assert!(poll!(&mut abort).is_pending());
    init.notify_one();
    bounded(abort).await.unwrap();
    assert_eq!(mock.ops(), [Op::Initiate, Op::Abort]);
}

#[tokio::test]
async fn flush_reuses_an_unchanged_tail_and_overwrites_an_extended_part() {
    let mock = Arc::new(Mock::default());
    let mut file = writer(&mock, 1);
    let prefix = b"prefix";
    file.write_all(prefix).await.unwrap();
    file.flush().await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), prefix.len() as u64);
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1)]);

    let mut part = vec![0x55; PART_SIZE];
    part[..prefix.len()].copy_from_slice(prefix);
    file.write_all(&part[prefix.len()..]).await.unwrap();
    file.write_all(b"tail").await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), (PART_SIZE + 4) as u64);
    assert_eq!(
        mock.ops(),
        [Op::Initiate, Op::Part(1), Op::Part(1), Op::Part(2)]
    );
    file.shutdown().await.unwrap();

    assert_eq!(
        mock.ops(),
        [
            Op::Initiate,
            Op::Part(1),
            Op::Part(1),
            Op::Part(2),
            Op::Complete
        ]
    );
    mock.assert_bodies(Op::Part(1), &[prefix, &part]);
    mock.assert_bodies(Op::Part(2), &[b"tail"]);
    mock.assert_manifest(&[1, 2]);
}

#[tokio::test]
async fn cancelled_flush_cannot_race_a_new_body_for_the_same_part() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Part(1), gate.clone())],
        ..Mock::default()
    });
    let mut file = writer(&mock, 2);
    file.write_all(b"before").await.unwrap();
    {
        let mut flush = pin!(file.flush());
        pending_until(flush.as_mut(), &mock, |ops| ops.contains(&Op::Part(1))).await;
    }
    let mut finish = pin!(async {
        file.write_all(b" after").await?;
        file.shutdown().await
    });
    assert!(poll!(&mut finish).is_pending());
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1)]);
    gate.notify_one();
    bounded(finish).await.unwrap();

    assert_eq!(
        mock.ops(),
        [Op::Initiate, Op::Part(1), Op::Part(1), Op::Complete]
    );
    mock.assert_bodies(Op::Part(1), &[b"before", b"before after"]);
    mock.assert_manifest(&[1]);
}

#[tokio::test]
async fn gated_parts_bound_writes_and_complete_in_part_number_order() {
    for background in [false, true] {
        assert_gated_parts(background).await;
    }
}

async fn assert_gated_parts(background: bool) {
    let first = Arc::new(Notify::new());
    let second = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Part(1), first.clone()), (Op::Part(2), second.clone())],
        ..Mock::default()
    });
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .parallel_num(2)
        .background_io(background);
    let mut file = client(mock.clone())
        .create_writable_object_with_options(BUCKET, KEY, &options)
        .unwrap();
    let mut data = vec![0x11; 3 * PART_SIZE];
    data[PART_SIZE..2 * PART_SIZE].fill(0x22);
    data[2 * PART_SIZE..].fill(0x33);
    data.extend_from_slice(b"last");
    {
        let mut write = pin!(file.write_all(&data));
        pending_until(write.as_mut(), &mock, |ops| ops.len() >= 3).await;
        let ops = mock.ops();
        assert_eq!(ops.len(), 3, "only two part uploads may be in flight");
        assert_eq!(ops[0], Op::Initiate);
        assert!(ops.contains(&Op::Part(1)) && ops.contains(&Op::Part(2)));
        // Two in-flight parts and one filling buffer cannot accept the whole input.
        assert!(poll!(&mut write).is_pending());
        assert_eq!(mock.ops(), ops);

        // Free the second slot first. The write must progress without part 1's reply.
        second.notify_one();
        bounded(write).await.unwrap();
    }
    assert_eq!(file.position(), data.len() as u64);
    assert_eq!(file.checkpoint().unwrap().offset, 0);
    {
        let mut shutdown = pin!(file.shutdown());
        assert!(poll!(&mut shutdown).is_pending());
        assert!(!mock.ops().contains(&Op::Complete));
        first.notify_one();
        bounded(shutdown).await.unwrap();
    }

    assert_eq!(mock.ops().len(), 6);
    for (i, part) in data.chunks(PART_SIZE).enumerate() {
        mock.assert_bodies(Op::Part(i as i32 + 1), &[part]);
    }
    mock.assert_manifest(&[1, 2, 3, 4]);
}

#[tokio::test]
async fn checkpoint_advances_when_a_gap_closes_but_excludes_the_provisional_tail() {
    let first = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Part(1), first.clone())],
        return_part_crc64: true,
        ..Mock::default()
    });
    let mut file = writer(&mock, 2);
    let mut data = vec![0x11; 2 * PART_SIZE];
    data[PART_SIZE..].fill(0x22);
    bounded(file.write_all(&data)).await.unwrap();
    bounded(file.write_all(b"tail")).await.unwrap();
    mock.wait_for(|ops| ops.contains(&Op::Part(2))).await;
    let checkpoint = file.checkpoint().unwrap();
    assert_eq!(checkpoint.offset, 0);
    assert_eq!(checkpoint.crc64, Some(0));

    first.notify_one();
    bounded(file.flush()).await.unwrap();
    let checkpoint = file.checkpoint().unwrap();
    assert_eq!(checkpoint.offset, data.len() as u64);
    assert_eq!(checkpoint.crc64, Some(crate::utils::calc_crc64(0, &data)));
    assert_eq!(file.position(), checkpoint.offset + 4);
    mock.assert_bodies(Op::Part(3), &[b"tail"]);
}

#[tokio::test]
async fn explicit_abort_cleans_up_an_inflight_session_but_drop_does_not() {
    for abort in [true, false] {
        let gate = Arc::new(Notify::new());
        let mock = Arc::new(Mock {
            gates: vec![(Op::Part(1), gate.clone())],
            ..Mock::default()
        });
        let mut file = writer(&mock, 1);
        file.write_all(b"pending").await.unwrap();
        {
            let mut flush = pin!(file.flush());
            pending_until(flush.as_mut(), &mock, |ops| ops.contains(&Op::Part(1))).await;
        }
        if abort {
            bounded(file.abort()).await.unwrap();
            assert!(file.write_all(b"late").await.is_err());
        }
        drop(file);
        gate.notify_one();
        tokio::task::yield_now().await;
        let expected = if abort {
            &[Op::Initiate, Op::Part(1), Op::Abort][..]
        } else {
            &[Op::Initiate, Op::Part(1)][..]
        };
        assert_eq!(mock.ops(), expected);
    }
}

#[tokio::test]
async fn dropping_the_writer_stops_the_background_worker() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Initiate, gate.clone())],
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    file.write_all(&vec![0x42; PART_SIZE]).await.unwrap();
    mock.wait_for(|ops| ops.contains(&Op::Initiate)).await;

    drop(file);
    gate.notify_one();
    tokio::time::sleep(Duration::from_millis(20)).await;

    assert_eq!(mock.ops(), [Op::Initiate]);
}

#[tokio::test]
async fn failed_part_is_sticky_and_preserves_the_confirmed_prefix() {
    for background_io in [false, true] {
        assert_failed_part_is_sticky(background_io).await;
    }
}

async fn assert_failed_part_is_sticky(background_io: bool) {
    let abort_gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Abort, abort_gate.clone())],
        fail: Some(Op::Part(2)),
        ..Mock::default()
    });
    let mut file = client(mock.clone())
        .create_writable_object_with_options(
            BUCKET,
            KEY,
            &CreateOptions::default()
                .part_size(PART_SIZE)
                .parallel_num(1)
                .background_io(background_io),
        )
        .unwrap();
    file.write_all(&vec![0x42; PART_SIZE]).await.unwrap();
    file.flush().await.unwrap();
    let accepted = bounded(file.write(&vec![0x55; PART_SIZE])).await.unwrap();
    assert_eq!(accepted, PART_SIZE);
    assert_eq!(file.position(), 2 * PART_SIZE as u64);
    let error = bounded(file.flush()).await.unwrap_err();
    let repeated = file.shutdown().await.unwrap_err();
    assert_eq!(error.to_string(), repeated.to_string());
    assert!(file.write_all(b"late").await.is_err());
    assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Part(2)]);

    {
        let mut abort = pin!(file.abort());
        pending_until(abort.as_mut(), &mock, |ops| ops.contains(&Op::Abort)).await;
    }
    assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
    abort_gate.notify_one();
    bounded(file.abort()).await.unwrap();
    let checkpoint = file.checkpoint().unwrap();
    assert_eq!(checkpoint.upload_id, UPLOAD_ID);
    assert_eq!(checkpoint.offset, PART_SIZE as u64);
    assert_eq!(
        mock.ops(),
        [Op::Initiate, Op::Part(1), Op::Part(2), Op::Abort]
    );
}

#[tokio::test]
async fn cancelling_shutdown_wait_does_not_repeat_the_commit() {
    let gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Put, gate.clone())],
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    file.write_all(b"commit once").await.unwrap();
    {
        let mut shutdown = pin!(file.shutdown());
        pending_until(shutdown.as_mut(), &mock, |ops| ops.contains(&Op::Put)).await;
    }
    gate.notify_one();
    bounded(futures_util::io::AsyncWriteExt::close(&mut file))
        .await
        .unwrap();
    assert_eq!(mock.ops(), [Op::Put]);
    mock.assert_bodies(Op::Put, &[b"commit once"]);
}

#[tokio::test]
async fn cancelled_flush_keeps_initiation_for_shutdown_or_abort() {
    for abort in [false, true] {
        let gate = Arc::new(Notify::new());
        let mock = Arc::new(Mock {
            gates: vec![(Op::Initiate, gate.clone())],
            ..Mock::default()
        });
        let mut file = writer(&mock, 1);
        file.write_all(b"partial").await.unwrap();
        {
            let mut flush = pin!(file.flush());
            pending_until(flush.as_mut(), &mock, |ops| ops.contains(&Op::Initiate)).await;
        }
        gate.notify_one();
        if abort {
            bounded(file.abort()).await.unwrap();
            assert_eq!(mock.ops(), [Op::Initiate, Op::Abort]);
        } else {
            bounded(file.shutdown()).await.unwrap();
            assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Complete]);
            mock.assert_bodies(Op::Part(1), &[b"partial"]);
        }
    }
}

#[tokio::test]
async fn no_such_upload_accepts_matching_head_including_the_provisional_tail() {
    let mut data = vec![0x42; PART_SIZE];
    data.extend_from_slice(b"tail");
    for (failure, attempts) in [
        (CompleteFailure::NoSuchUpload, 1),
        (CompleteFailure::TimeoutThenNoSuchUpload, 2),
    ] {
        let mock = Arc::new(Mock {
            complete_failure: Some(failure),
            head_object: Some((data.len(), Some(crate::utils::calc_crc64(0, &data)))),
            return_part_crc64: true,
            ..Mock::default()
        });
        let mut template = PutObjectRequest::default();
        template.set_header("x-oss-request-payer", "requester");
        let options = CreateOptions::default()
            .part_size(PART_SIZE)
            .create_parameter(template)
            .operation_options(OperationOptions::default().with_retry_max_attempts(2));
        let mut file = client(mock.clone())
            .create_writable_object_with_options(BUCKET, KEY, &options)
            .unwrap();
        file.write_all(&data).await.unwrap();
        file.flush().await.unwrap();
        assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
        bounded(file.shutdown()).await.unwrap();
        file.shutdown().await.unwrap();
        let mut expected = vec![Op::Initiate, Op::Part(1), Op::Part(2)];
        expected.extend(std::iter::repeat_n(Op::Complete, attempts));
        expected.push(Op::Head);
        assert_eq!(mock.ops(), expected);
        assert_eq!(
            mock.sent.lock().unwrap().last().unwrap().headers["x-oss-request-payer"],
            "requester"
        );
    }
}

#[tokio::test]
async fn ambiguous_complete_preserves_the_error_without_matching_content() {
    let data = vec![0x42; PART_SIZE];
    let crc = crate::utils::calc_crc64(0, &data);
    let timeout = CompleteFailure::TimeoutThenNoSuchUpload;
    let metadata = Some((PART_SIZE, Some(crc)));
    for (name, failure, part_crc, head_object, expected_complete, expected_heads) in [
        ("missing part checksum", timeout, false, metadata, 2, 0),
        (
            "missing object",
            CompleteFailure::NoSuchUpload,
            true,
            None,
            1,
            1,
        ),
        (
            "missing object checksum",
            timeout,
            true,
            Some((PART_SIZE, None)),
            2,
            1,
        ),
        (
            "mismatched size",
            timeout,
            true,
            Some((PART_SIZE + 1, Some(crc))),
            2,
            1,
        ),
        (
            "mismatched checksum",
            timeout,
            true,
            Some((PART_SIZE, Some(crc ^ 1))),
            2,
            1,
        ),
    ] {
        let mock = Arc::new(Mock {
            complete_failure: Some(failure),
            head_object,
            return_part_crc64: part_crc,
            ..Mock::default()
        });
        let options = CreateOptions::default()
            .part_size(PART_SIZE)
            .operation_options(OperationOptions::default().with_retry_max_attempts(2));
        let mut file = client(mock.clone())
            .create_writable_object_with_options(BUCKET, KEY, &options)
            .unwrap();
        file.write_all(&data).await.unwrap();
        let error = bounded(file.shutdown()).await.unwrap_err();
        assert!(
            error.to_string().contains("NoSuchUpload"),
            "{name}: {error}"
        );
        let calls = mock.ops();
        assert_eq!(
            calls.iter().filter(|&&op| op == Op::Complete).count(),
            expected_complete,
            "{name}"
        );
        assert_eq!(
            calls.iter().filter(|&&op| op == Op::Head).count(),
            expected_heads,
            "{name}"
        );
    }
}

#[tokio::test]
async fn failed_commit_is_not_reissued_or_automatically_aborted() {
    let mock = Arc::new(Mock {
        fail: Some(Op::Complete),
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    file.write_all(&vec![0; PART_SIZE]).await.unwrap();
    let error = file.shutdown().await.unwrap_err();
    assert_eq!(
        file.shutdown().await.unwrap_err().to_string(),
        error.to_string()
    );
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::Complete]);
    assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
    file.abort().await.unwrap();
    assert_eq!(file.checkpoint().unwrap().offset, PART_SIZE as u64);
    assert_eq!(
        mock.ops(),
        [Op::Initiate, Op::Part(1), Op::Complete, Op::Abort]
    );
}

#[tokio::test]
async fn only_supported_template_settings_follow_the_upload_path() {
    for size in [16, PART_SIZE] {
        let mock = Arc::new(Mock::default());
        let mut attributes = PutObjectRequest {
            bucket: Some("InvalidBucket".into()),
            key: Some("ignored-template-key".into()),
            content_type: Some("application/custom".into()),
            object_acl: Some("private".into()),
            body: Some(RequestBody::empty()),
            progress: Some(Arc::new(|_, _, _| {})),
            content_length: Some(1),
            content_md5: Some("ignored-md5".into()),
            callback: Some("ignored-callback".into()),
            callback_var: Some("ignored-callback-var".into()),
            traffic_limit: Some(245760),
            ..Default::default()
        };
        attributes.metadata.insert("owner".into(), "sample".into());
        attributes.set_header("X-OSS-Request-Payer", "requester");
        attributes.set_header("X-Template-Header", "ignored");
        attributes.set_header("Content-Length", "1");
        attributes.set_header("Content-MD5", "ignored-md5");
        attributes.set_parameter("template-query", "ignored");
        let timeout = Duration::from_secs(7);
        let options = CreateOptions::default();
        assert!(options.create_parameter.is_none());
        let options = options
            .part_size(PART_SIZE)
            .create_parameter(attributes)
            .operation_options(OperationOptions::default().with_read_write_timeout(timeout));
        let template = options.create_parameter.as_ref().unwrap();
        assert!(template.progress.is_none());
        assert!(template.get_parameters().is_empty());
        assert_eq!(template.get_headers().len(), 1);
        assert_eq!(template.get_headers()["x-oss-request-payer"], "requester");
        let mut file = client(mock.clone())
            .create_writable_object_with_options(BUCKET, KEY, &options)
            .unwrap();
        file.write_all(&vec![0; size]).await.unwrap();
        file.shutdown().await.unwrap();
        let sent = mock.sent.lock().unwrap();
        for request in sent.iter() {
            assert_eq!(request.headers["x-oss-request-payer"], "requester");
            assert_eq!(request.read_write_timeout, Some(timeout));
            if request.op == Op::Initiate {
                assert!(!request.headers.contains_key("x-oss-object-acl"));
            }
            for ignored in [
                "x-template-header",
                "x-oss-callback",
                "x-oss-callback-var",
                "x-oss-traffic-limit",
            ] {
                assert!(!request.headers.contains_key(ignored), "{ignored}");
            }
            assert!(
                request
                    .headers
                    .get("content-md5")
                    .is_none_or(|value| value != "ignored-md5")
            );
        }
        let data = sent
            .iter()
            .find(|request| matches!(request.op, Op::Put | Op::Part(1)))
            .unwrap();
        assert_eq!(data.body.as_ref(), vec![0; size]);
        assert!(
            data.headers
                .get("content-length")
                .is_none_or(|value| value != "1")
        );
        assert_eq!(sent[0].headers["content-type"], "application/custom");
        assert_eq!(sent[0].headers["x-oss-meta-owner"], "sample");
        assert_eq!(sent.last().unwrap().headers["x-oss-object-acl"], "private");
    }
}

#[test]
fn invalid_targets_and_configuration_fail_before_any_request() {
    let mock = Arc::new(Mock::default());
    let client = client(mock.clone());
    assert!(client.create_writable_object("InvalidBucket", KEY).is_err());
    assert!(client.create_writable_object(BUCKET, "").is_err());
    for options in [
        CreateOptions::default().part_size(PART_SIZE - 1),
        CreateOptions::default().part_size(usize::MAX),
        CreateOptions::default().parallel_num(usize::MAX),
    ] {
        let error = client
            .create_writable_object_with_options(BUCKET, KEY, &options)
            .expect_err("options out of range must fail before any request");
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::InvalidInput
        );
    }
    assert!(mock.ops().is_empty());
}

fn list_page(parts: &[(i32, usize, usize, Option<u64>)], next: Option<i32>) -> String {
    use std::fmt::Write as _;

    let mut xml = format!(
        "<ListPartsResult><Bucket>{BUCKET}</Bucket><Key>{KEY}</Key><UploadId>{UPLOAD_ID}</UploadId>\
         <IsTruncated>{}</IsTruncated>",
        next.is_some()
    );
    if let Some(next) = next {
        write!(xml, "<NextPartNumberMarker>{next}</NextPartNumberMarker>").unwrap();
    }
    for &(number, size, index, crc64) in parts {
        write!(
            xml,
            "<Part><PartNumber>{number}</PartNumber><Size>{size}</Size><ETag>{}</ETag>",
            etag(index)
        )
        .unwrap();
        if let Some(crc64) = crc64 {
            write!(xml, "<HashCrc64ecma>{crc64}</HashCrc64ecma>").unwrap();
        }
        xml.push_str("</Part>");
    }
    xml.push_str("</ListPartsResult>");
    xml
}

#[tokio::test]
async fn reconstructed_checkpoint_resumes_across_pages_and_replays_the_tail() {
    let data = vec![0x42; 2 * PART_SIZE];
    let part_crc64 = Some(crate::utils::calc_crc64(0, &data[..PART_SIZE]));
    let complete_gate = Arc::new(Notify::new());
    let mock = Arc::new(Mock {
        gates: vec![(Op::Complete, complete_gate.clone())],
        return_part_crc64: true,
        list_pages: vec![
            (0, list_page(&[(1, PART_SIZE, 1, part_crc64)], Some(1))),
            (
                1,
                list_page(
                    &[
                        (2, PART_SIZE, 2, part_crc64),
                        (3, 3, 3, None),
                        (4, PART_SIZE, 4, None),
                    ],
                    Some(4),
                ),
            ),
        ],
        ..Mock::default()
    });
    let client = client(mock.clone());
    let mut template = PutObjectRequest {
        object_acl: Some("private".into()),
        forbid_overwrite: Some("true".into()),
        ..Default::default()
    };
    template.set_header("x-oss-request-payer", "requester");
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .parallel_num(1)
        .create_parameter(template.clone());
    let mut file = client
        .create_writable_object_with_options(BUCKET, KEY, &options)
        .unwrap();
    assert!(file.checkpoint().is_none());
    file.write_all(&data).await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.checkpoint().unwrap().offset, (2 * PART_SIZE) as u64);
    file.write_all(b"old").await.unwrap();
    file.flush().await.unwrap();
    let checkpoint = file.checkpoint().unwrap();
    assert_eq!(file.position(), (2 * PART_SIZE + 3) as u64);
    assert_eq!(checkpoint.offset, (2 * PART_SIZE) as u64);
    drop(file);

    let crc64 = crate::utils::calc_crc64(0, &data);
    assert_eq!(checkpoint.upload_id, UPLOAD_ID);
    assert_eq!(checkpoint.part_size, PART_SIZE as u64);
    assert_eq!(checkpoint.crc64, Some(crc64));
    let checkpoint = WriteCheckpoint {
        upload_id: checkpoint.upload_id,
        part_size: checkpoint.part_size,
        offset: checkpoint.offset,
        crc64: checkpoint.crc64,
    };
    let timeout = Duration::from_secs(8);
    let options = CreateOptions::default()
        .create_parameter(template)
        .operation_options(OperationOptions::default().with_read_write_timeout(timeout));
    let mut resumed = client
        .open_writable_object_with_options(BUCKET, KEY, &checkpoint, &options)
        .await
        .unwrap();
    assert_eq!(resumed.position(), checkpoint.offset);
    let restored_checkpoint = resumed.checkpoint().unwrap();
    assert_eq!(restored_checkpoint.offset, checkpoint.offset);
    assert_eq!(restored_checkpoint.crc64, checkpoint.crc64);
    assert_eq!(
        mock.ops(),
        [
            Op::Initiate,
            Op::Part(1),
            Op::Part(2),
            Op::Part(3),
            Op::List(0),
            Op::List(1)
        ]
    );
    let mut replayed_tail = vec![0x24; PART_SIZE];
    replayed_tail[..13].copy_from_slice(b"replayed tail");
    resumed.write_all(&replayed_tail).await.unwrap();
    resumed.flush().await.unwrap();
    let advanced_checkpoint = resumed.checkpoint().unwrap();
    assert_eq!(advanced_checkpoint.offset, (3 * PART_SIZE) as u64);
    assert_eq!(
        advanced_checkpoint.crc64,
        Some(crate::utils::calc_crc64(crc64, &replayed_tail))
    );
    {
        let mut shutdown = pin!(resumed.shutdown());
        pending_until(shutdown.as_mut(), &mock, |ops| ops.contains(&Op::Complete)).await;
    }
    assert_eq!(
        resumed.checkpoint().unwrap().offset,
        advanced_checkpoint.offset
    );
    complete_gate.notify_one();
    bounded(resumed.shutdown()).await.unwrap();
    let committed_checkpoint = resumed.checkpoint().unwrap();
    assert_eq!(
        committed_checkpoint.upload_id,
        advanced_checkpoint.upload_id
    );
    assert_eq!(committed_checkpoint.offset, advanced_checkpoint.offset);
    assert_eq!(committed_checkpoint.crc64, advanced_checkpoint.crc64);

    mock.assert_bodies(Op::Part(3), &[b"old", &replayed_tail]);
    mock.assert_manifest(&[1, 2, 3]);
    let sent = mock.sent.lock().unwrap();
    for request in &sent[4..] {
        assert_eq!(request.headers["x-oss-request-payer"], "requester");
        assert_eq!(request.read_write_timeout, Some(timeout));
    }
    let complete = sent.last().unwrap();
    assert_eq!(complete.headers["x-oss-object-acl"], "private");
    assert_eq!(complete.headers["x-oss-forbid-overwrite"], "true");
}

#[tokio::test]
async fn zero_offset_resume_does_not_publish_a_provisional_part() {
    let mock = Arc::new(Mock {
        list_pages: vec![(0, list_page(&[(1, 3, 1, None)], None))],
        ..Mock::default()
    });
    let mut file = writer(&mock, 1);
    file.write_all(b"old").await.unwrap();
    file.flush().await.unwrap();
    let checkpoint = file.checkpoint().unwrap();
    assert_eq!(checkpoint.offset, 0);
    drop(file);

    let mut resumed = client(mock.clone())
        .open_writable_object(BUCKET, KEY, &checkpoint)
        .await
        .unwrap();
    assert_eq!(resumed.position(), 0);
    assert_eq!(
        resumed.shutdown().await.unwrap_err().kind(),
        std::io::ErrorKind::InvalidInput
    );
    assert_eq!(mock.ops(), [Op::Initiate, Op::Part(1), Op::List(0)]);
    resumed.write_all(b"new data").await.unwrap();
    resumed.shutdown().await.unwrap();
    mock.assert_bodies(Op::Part(1), &[b"old", b"new data"]);
    mock.assert_manifest(&[1]);
}

#[tokio::test]
async fn resume_accepts_a_contiguous_prefix_without_a_checksum() {
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: PART_SIZE as u64,
        crc64: None,
    };
    let mock = Arc::new(Mock {
        list_pages: vec![(
            0,
            list_page(
                &[(1, PART_SIZE, 1, None), (2, 3, 2, None), (2, 3, 3, None)],
                None,
            ),
        )],
        ..Mock::default()
    });
    let resumed = client(mock.clone())
        .open_writable_object(BUCKET, KEY, &checkpoint)
        .await
        .unwrap();
    assert_eq!(resumed.position(), checkpoint.offset);
    assert_eq!(resumed.checkpoint().unwrap().crc64, None);
    assert_eq!(mock.ops(), [Op::List(0)]);
}

#[tokio::test]
async fn resume_leaves_missing_listed_etag_to_completion() {
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: PART_SIZE as u64,
        crc64: None,
    };
    let mock = Arc::new(Mock {
        list_pages: vec![(
            0,
            format!(
                "<ListPartsResult><Part><PartNumber>1</PartNumber>\
                 <Size>{PART_SIZE}</Size></Part></ListPartsResult>"
            ),
        )],
        fail: Some(Op::Complete),
        ..Mock::default()
    });
    let mut resumed = client(mock.clone())
        .open_writable_object(BUCKET, KEY, &checkpoint)
        .await
        .unwrap();
    assert_eq!(resumed.position(), checkpoint.offset);
    assert!(resumed.shutdown().await.is_err());
    assert_eq!(mock.ops(), [Op::List(0), Op::Complete]);
    mock.assert_bodies(
        Op::Complete,
        &[b"<CompleteMultipartUpload><Part><PartNumber>1</PartNumber></Part></CompleteMultipartUpload>"],
    );
}

#[tokio::test]
async fn resume_rejects_missing_or_mismatched_part_size() {
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: PART_SIZE as u64,
        crc64: None,
    };
    for size in [String::new(), format!("<Size>{}</Size>", PART_SIZE - 1)] {
        let mock = Arc::new(Mock {
            list_pages: vec![(
                0,
                format!(
                    "<ListPartsResult><Part><PartNumber>1</PartNumber>{size}\
                     </Part></ListPartsResult>"
                ),
            )],
            ..Mock::default()
        });
        let error = client(mock.clone())
            .open_writable_object(BUCKET, KEY, &checkpoint)
            .await
            .err()
            .unwrap();
        assert!(
            error
                .to_string()
                .contains("part 1 size does not match checkpoint")
        );
        assert_eq!(mock.ops(), [Op::List(0)]);
    }
}

#[tokio::test]
async fn resume_checks_the_service_for_offsets_beyond_the_old_part_limit() {
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: 10_001 * PART_SIZE as u64,
        crc64: None,
    };
    let mock = Arc::new(Mock {
        list_pages: vec![(0, list_page(&[], None))],
        ..Mock::default()
    });
    let error = client(mock.clone())
        .open_writable_object(BUCKET, KEY, &checkpoint)
        .await
        .err()
        .unwrap();
    assert!(error.to_string().contains("confirmed parts are missing"));
    assert_eq!(mock.ops(), [Op::List(0)]);
}

#[tokio::test]
async fn resume_rejects_unverified_prefixes() {
    let checkpoint = WriteCheckpoint {
        upload_id: UPLOAD_ID.into(),
        part_size: PART_SIZE as u64,
        offset: (2 * PART_SIZE) as u64,
        crc64: Some(0),
    };
    for (parts, expected) in [
        (vec![(1, PART_SIZE, 1, None)], "confirmed parts are missing"),
        (vec![(2, PART_SIZE, 2, None)], "expected part number 1"),
        (
            vec![(1, PART_SIZE, 1, None), (1, PART_SIZE, 1, None)],
            "part number",
        ),
        (vec![(0, PART_SIZE, 1, None)], "part number"),
        (
            vec![(1, PART_SIZE, 1, Some(0)), (2, PART_SIZE, 2, Some(1))],
            "CRC64",
        ),
        (
            vec![(1, PART_SIZE, 1, Some(0)), (2, PART_SIZE, 2, None)],
            "CRC64",
        ),
    ] {
        let mock = Arc::new(Mock {
            list_pages: vec![(0, list_page(&parts, None))],
            ..Mock::default()
        });
        let error = client(mock.clone())
            .open_writable_object(BUCKET, KEY, &checkpoint)
            .await
            .err()
            .unwrap();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::InvalidData
        );
        assert!(error.to_string().contains(expected), "{error}");
        assert_eq!(mock.ops(), [Op::List(0)]);
    }

    let expired = Arc::new(Mock {
        fail: Some(Op::List(0)),
        ..Mock::default()
    });
    let error = client(expired.clone())
        .open_writable_object(BUCKET, KEY, &checkpoint)
        .await
        .err()
        .unwrap();
    assert!(error.to_string().contains("NoSuchUpload"), "{error}");
    assert_eq!(expired.ops(), [Op::List(0)]);

    let mock = Arc::new(Mock::default());
    for invalid in [
        WriteCheckpoint {
            upload_id: " ".into(),
            ..checkpoint.clone()
        },
        WriteCheckpoint {
            part_size: 0,
            ..checkpoint.clone()
        },
        WriteCheckpoint {
            part_size: u64::MAX,
            ..checkpoint.clone()
        },
        WriteCheckpoint {
            offset: 1,
            ..checkpoint
        },
    ] {
        let error = client(mock.clone())
            .open_writable_object(BUCKET, KEY, &invalid)
            .await
            .expect_err("a snapshot that fails validation must not resume");
        let error = error.downcast_ref::<std::io::Error>().unwrap();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert!(
            error.to_string().starts_with("invalid write checkpoint:"),
            "{error}"
        );
    }
    assert!(mock.ops().is_empty());
}
