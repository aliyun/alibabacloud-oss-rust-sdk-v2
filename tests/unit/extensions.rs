//! The extension methods, seen through the public client with a scripted transport.
//!
//! Each case is the answer that decides the wrapper's result: a response that says the
//! object or bucket is there, one that says it is not, one that says something else, and
//! a transport that never answered. The file-backed wrapper is read the same way, and the
//! state it leaves the request in is part of every case.

use std::collections::VecDeque;
use std::io;
use std::sync::{Arc, Mutex};

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_v2::models::{GetObjectRequest, PutObjectRequest};
use alibabacloud_oss_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_v2::{
    BodyStream, ClientError, OperationOptions, RequestBody, ServiceError, TransportError,
    TransportErrorCode,
};
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::TryStreamExt;
use http::StatusCode;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// How the transport answers: a status with a body, no response at all, or none ever.
enum Answer {
    Response(u16, String),
    /// A body read as chunks, as a download meets it.
    Get(Vec<(&'static str, String)>, Vec<Chunk>),
    Failure,
    /// Stays pending until the send is cancelled, as an outer `select!` leaves it.
    Pending,
}

impl Answer {
    /// A GET answer: `headers` as the response states them, `chunks` as its body yields them.
    fn get(status: u16, headers: Vec<(&'static str, String)>, chunks: Vec<Chunk>) -> Self {
        let mut stated = vec![("x-scripted-status", status.to_string())];
        stated.extend(headers);
        Self::Get(stated, chunks)
    }
}

/// One step of a scripted body.
enum Chunk {
    Bytes(Vec<u8>),
    /// Ends the body with what the transport met.
    Broken(BoxError),
    /// Stops answering here, once the bytes before it have been read.
    Stalled,
}

impl Chunk {
    fn bytes(data: &[u8]) -> Self {
        Self::Bytes(data.to_vec())
    }

    /// A body cut short by the connection, which is what a download resumes from.
    fn broke() -> Self {
        Self::Broken(Box::new(TransportError::new(
            TransportErrorCode::SendRecvError,
            "send/receive error",
        )))
    }
}

/// Answers with the scripted responses in order, and records the method and URL of
/// every request -- which is how the wrapper's underlying operation is identified --
/// along with the bytes each request body yields and the conditions a request stated.
struct Scripted {
    answers: Mutex<VecDeque<Answer>>,
    requests: Mutex<Vec<String>>,
    bodies: Mutex<Vec<Vec<u8>>>,
    ranges: Mutex<Vec<Option<String>>>,
    behaviors: Mutex<Vec<Option<String>>>,
    matches: Mutex<Vec<Option<String>>>,
    parked: Arc<tokio::sync::Notify>,
}

impl Scripted {
    fn new(answers: Vec<Answer>) -> Arc<Self> {
        Arc::new(Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
            bodies: Mutex::new(Vec::new()),
            ranges: Mutex::new(Vec::new()),
            behaviors: Mutex::new(Vec::new()),
            matches: Mutex::new(Vec::new()),
            parked: Arc::new(tokio::sync::Notify::new()),
        })
    }

    /// `METHOD URL` for each request, in order.
    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    /// The body of each request, read to the end.
    fn bodies(&self) -> Vec<Vec<u8>> {
        self.bodies.lock().unwrap().clone()
    }

    /// The `Range` of each request, in order.
    fn ranges(&self) -> Vec<Option<String>> {
        self.ranges.lock().unwrap().clone()
    }

    /// The `x-oss-range-behavior` of each request, in order.
    fn behaviors(&self) -> Vec<Option<String>> {
        self.behaviors.lock().unwrap().clone()
    }

    /// The `If-Match` of each request, in order.
    fn matches(&self) -> Vec<Option<String>> {
        self.matches.lock().unwrap().clone()
    }

    /// Resolves once a send has read its request body and stopped answering.
    async fn waiting(&self) {
        self.parked.notified().await;
    }
}

/// The status of a scripted response, kept out of the headers the client reads.
const SCRIPTED_STATUS: &str = "x-scripted-status";

fn header(headers: &[(&'static str, String)], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(stated, _)| stated.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.clone())
}

#[async_trait]
impl HttpTransport for Scripted {
    async fn send(
        &self,
        request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, BoxError> {
        self.requests
            .lock()
            .unwrap()
            .push(format!("{} {}", request.method, request.uri));
        self.ranges
            .lock()
            .unwrap()
            .push(header_of(request, "range"));
        self.behaviors
            .lock()
            .unwrap()
            .push(header_of(request, "x-oss-range-behavior"));
        self.matches
            .lock()
            .unwrap()
            .push(header_of(request, "if-match"));

        let answer = self
            .answers
            .lock()
            .unwrap()
            .pop_front()
            .expect("the wrapper sent more requests than scripted");

        // A request body is a fresh cursor per attempt, which is what a retried
        // upload of a file relies on. A body that cannot be read fails the send,
        // as it does on a real transport.
        let mut drained = Vec::new();
        if let Some(content) = request.body.as_ref() {
            let mut chunks = content.span_source();
            while let Some(chunk) = chunks.try_next().await? {
                drained.extend_from_slice(&chunk);
            }
        }
        self.bodies.lock().unwrap().push(drained);

        match answer {
            // The body is read and the wait begins: the caller is suspended inside the
            // transport from here on, which is the moment a cancellation is aimed at.
            Answer::Pending => {
                self.parked.notify_one();
                std::future::pending().await
            }
            Answer::Failure => Err("connection refused".into()),
            Answer::Response(status, body) => Ok(ResponseMessage {
                status: StatusCode::from_u16(status).unwrap(),
                headers: http::HeaderMap::new(),
                body: ResponseBody::Buffered(Bytes::from(body)),
                request_target: request.request_target(),
            }),
            Answer::Get(headers, chunks) => {
                let mut stated = http::HeaderMap::new();
                for (name, value) in &headers {
                    if *name == SCRIPTED_STATUS {
                        continue;
                    }
                    stated.insert(
                        name.parse::<http::HeaderName>().unwrap(),
                        value.parse().unwrap(),
                    );
                }
                let status: u16 = header(&headers, SCRIPTED_STATUS).unwrap().parse().unwrap();

                let parked = self.parked.clone();
                let body = BodyStream::new(futures_util::stream::unfold(
                    chunks.into_iter(),
                    move |mut rest| {
                        let parked = parked.clone();
                        async move {
                            match rest.next()? {
                                Chunk::Bytes(data) => Some((Ok(Bytes::from(data)), rest)),
                                Chunk::Broken(err) => Some((Err(err), rest)),
                                // The bytes read so far are with the caller; the wait after
                                // them is where a download is cancelled.
                                Chunk::Stalled => {
                                    parked.notify_one();
                                    std::future::pending::<()>().await;
                                    unreachable!()
                                }
                            }
                        }
                    },
                ));

                Ok(ResponseMessage {
                    status: StatusCode::from_u16(status).unwrap(),
                    headers: stated,
                    body: ResponseBody::Stream(body),
                    request_target: request.request_target(),
                })
            }
        }
    }
}

/// A header of a request as it reached the transport.
fn header_of(request: &RequestMessage, name: &str) -> Option<String> {
    request.headers.iter().find_map(|(stated, value)| {
        stated
            .as_str()
            .eq_ignore_ascii_case(name)
            .then(|| value.to_str().unwrap_or_default().to_string())
    })
}

fn client_with(transport: Arc<Scripted>) -> Client {
    client_retrying_with(transport, 1)
}

/// A client whose own budget is `attempts`, so a per-operation option can be told apart
/// from it. The budget belongs to the retryer, which is what an operation falls back to.
fn client_retrying_with(transport: Arc<Scripted>, attempts: u32) -> Client {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_retryer(Arc::new(
            alibabacloud_oss_v2::retry::Standard::default()
                .with_max_attempts(attempts)
                // Retrying costs a delay, and these tests count requests rather than wait.
                .with_backoff(Box::new(
                    alibabacloud_oss_v2::retry::FixedDelayBackoff::new(std::time::Duration::ZERO),
                )),
        ))
        .with_http_transport(transport);
    Client::new(&config).unwrap()
}

/// A response with only a status, as a HEAD request leaves it.
fn head(status: u16) -> Answer {
    Answer::Response(status, String::new())
}

/// A response whose error body carries `code`, which is what a GET error reads as.
fn service_error(status: u16, code: &str) -> Answer {
    Answer::Response(
        status,
        format!("<Error><Code>{code}</Code><Message>{code}.</Message></Error>"),
    )
}

const ACL_BODY: &str = "<AccessControlPolicy><Owner><ID>owner</ID></Owner>\
                        <AccessControlList><Grant>private</Grant></AccessControlList>\
                        </AccessControlPolicy>";

#[tokio::test]
async fn object_exist_answers_true_from_a_response() {
    let transport = Scripted::new(vec![head(200)]);
    let client = client_with(transport.clone());

    assert!(client.is_object_exist("bucket", "key").await.unwrap());
    assert_eq!(
        transport.requests(),
        vec!["HEAD https://bucket.oss-cn-hangzhou.aliyuncs.com/key?objectMeta"]
    );
}

#[tokio::test]
async fn object_exist_answers_false_when_the_object_is_missing() {
    // A missing object is either described as such, or -- because a HEAD response has
    // no body -- left as a bare 404.
    for missing in [
        service_error(404, "NoSuchKey"),
        Answer::Response(404, String::new()),
    ] {
        let client = client_with(Scripted::new(vec![missing]));
        assert!(!client.is_object_exist("bucket", "key").await.unwrap());
    }
}

#[tokio::test]
async fn object_exist_reports_what_it_cannot_read_as_absence() {
    // 403 is an answer about the request, not about the object.
    let transport = Scripted::new(vec![service_error(403, "InvalidAccessKeyId")]);
    let client = client_with(transport.clone());

    let err = client.is_object_exist("bucket", "key").await.unwrap_err();
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 403);
    assert_eq!(service_error.error_code(), "InvalidAccessKeyId");
    assert_eq!(transport.requests().len(), 1);

    // And a transport that never answered says nothing at all.
    let client = client_with(Scripted::new(vec![Answer::Failure]));
    let err = client.is_object_exist("bucket", "key").await.unwrap_err();
    assert!(err.downcast_ref::<ServiceError>().is_none());
    assert_eq!(err.to_string(), "connection refused");
}

#[tokio::test]
async fn bucket_exist_answers_true_from_a_response() {
    let transport = Scripted::new(vec![Answer::Response(200, ACL_BODY.to_string())]);
    let client = client_with(transport.clone());

    assert!(client.is_bucket_exist("bucket").await.unwrap());
    assert_eq!(
        transport.requests(),
        vec!["GET https://bucket.oss-cn-hangzhou.aliyuncs.com/?acl"]
    );
}

#[tokio::test]
async fn bucket_exist_answers_false_only_for_no_such_bucket() {
    let client = client_with(Scripted::new(vec![service_error(404, "NoSuchBucket")]));
    assert!(!client.is_bucket_exist("bucket").await.unwrap());

    // Any other response says the bucket is there; the ACL was simply not readable.
    let client = client_with(Scripted::new(vec![service_error(403, "AccessDenied")]));
    assert!(client.is_bucket_exist("bucket").await.unwrap());

    // A failure to reach the service is not an answer about the bucket.
    let client = client_with(Scripted::new(vec![Answer::Failure]));
    let err = client.is_bucket_exist("bucket").await.unwrap_err();
    assert!(err.downcast_ref::<ServiceError>().is_none());
}

#[tokio::test]
async fn the_options_travel_to_the_underlying_request() {
    // 503 is retryable, so how many times the request was sent reads back which budget
    // the wrapper passed on.
    let transport = Scripted::new(
        (0..5)
            .map(|_| service_error(503, "ServiceUnavailable"))
            .collect(),
    );
    let client = client_retrying_with(transport.clone(), 3);

    let options = OperationOptions::default().with_retry_max_attempts(1);
    let err = client
        .is_object_exist_with_options("bucket", "key", options)
        .await
        .unwrap_err();
    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "ServiceUnavailable"
    );
    assert_eq!(transport.requests().len(), 1);

    // Zero is a budget too.
    let options = OperationOptions::default().with_retry_max_attempts(0);
    assert!(
        client
            .is_object_exist_with_options("bucket", "key", options)
            .await
            .is_err()
    );
    assert_eq!(transport.requests().len(), 2);

    // Unset: the client's three attempts.
    assert!(
        client
            .is_object_exist_with_options("bucket", "key", OperationOptions::default())
            .await
            .is_err()
    );
    assert_eq!(transport.requests().len(), 5);
}

/// A file under the temp directory, written fresh for the case that names it.
fn sample_file(name: &str, content: &[u8]) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join("oss_extensions_file_test");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path
}

fn put_request(key: &str) -> PutObjectRequest {
    PutObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some(key.to_string()),
        ..Default::default()
    }
}

#[tokio::test]
async fn put_from_file_uploads_the_file_and_leaves_no_body() {
    let path = sample_file("whole.bin", b"0123456789");
    let transport = Scripted::new(vec![head(200)]);
    let client = client_with(transport.clone());
    let mut request = put_request("whole.bin");

    let result = client
        .put_object_from_file(&mut request, &path)
        .await
        .unwrap();

    assert_eq!(result.status(), 200);
    assert_eq!(
        transport.requests(),
        vec!["PUT https://bucket.oss-cn-hangzhou.aliyuncs.com/whole.bin"]
    );
    assert_eq!(transport.bodies(), vec![b"0123456789".to_vec()]);
    assert!(
        request.body.is_none(),
        "the body the wrapper set is cleared on the way out"
    );
}

#[tokio::test]
async fn put_from_file_refuses_a_request_that_already_carries_a_body() {
    let path = sample_file("refused.bin", b"file bytes");
    let transport = Scripted::new(vec![head(200)]);
    let client = client_with(transport.clone());
    let mut request = PutObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("refused.bin".to_string()),
        body: Some(RequestBody::from_string("inline bytes")),
        ..Default::default()
    };

    let err = match client.put_object_from_file(&mut request, &path).await {
        Ok(_) => panic!("the upload was refused before it was sent"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<ClientError>().unwrap().code(),
        "InvalidParameter"
    );
    assert_eq!(transport.requests().len(), 0, "nothing was sent");
    assert_eq!(
        request.body.as_ref().unwrap().content_length(),
        Some(12),
        "the body the caller set survives the refusal"
    );
}

#[tokio::test]
async fn put_from_file_reports_an_unreadable_path_before_sending() {
    // The size of the body is taken up front, off the thread that polls the transfer,
    // and a path that cannot be answered ends the call before a request is built.
    let transport = Scripted::new((0..3).map(|_| head(200)).collect());
    let client = client_retrying_with(transport.clone(), 3);
    let mut request = put_request("missing.bin");

    let err = match client
        .put_object_from_file(
            &mut request,
            std::env::temp_dir().join("oss_extensions_file_test/absent.bin"),
        )
        .await
    {
        Ok(_) => panic!("the file is not there"),
        Err(err) => err,
    };

    let io_error = err
        .downcast_ref::<std::io::Error>()
        .expect("the answer of the operating system is reachable");
    assert_eq!(io_error.kind(), std::io::ErrorKind::NotFound);
    assert_eq!(transport.requests().len(), 0, "nothing was sent");
    assert!(request.body.is_none());
}

#[tokio::test]
async fn put_from_file_refuses_a_path_that_is_not_a_file() {
    let dir = std::env::temp_dir().join("oss_extensions_file_test");
    std::fs::create_dir_all(&dir).unwrap();
    let transport = Scripted::new(vec![head(200)]);
    let client = client_with(transport.clone());
    let mut request = put_request("a-directory");

    let err = match client.put_object_from_file(&mut request, &dir).await {
        Ok(_) => panic!("the path is a directory"),
        Err(err) => err,
    };

    let io_error = err.downcast_ref::<std::io::Error>().unwrap();
    assert_eq!(io_error.kind(), std::io::ErrorKind::IsADirectory);
    assert_eq!(transport.requests().len(), 0, "nothing was sent");
    assert!(request.body.is_none());
}

#[tokio::test]
async fn put_from_file_clears_the_body_of_a_cancelled_upload() {
    let transport = Scripted::new(vec![Answer::Pending]);
    let client = client_with(transport.clone());
    let path = sample_file("cancelled.bin", b"0123456789");
    let mut request = put_request("cancelled.bin");

    // The future is dropped while the send is still pending, as an outer `select!`
    // or a task abort leaves it. The transport reports the wait it is parked in, which
    // aims the drop at the middle of a send rather than at a length of time.
    let outcome = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        tokio::select! {
            biased;
            _ = transport.waiting() => {}
            _ = client.put_object_from_file(&mut request, &path) =>
                panic!("the upload ended while the transport was scripted to hang"),
        }
    })
    .await;
    assert!(
        outcome.is_ok(),
        "the transport never reported that it was waiting"
    );
    assert_eq!(transport.requests().len(), 1);
    assert!(
        request.body.is_none(),
        "a cancelled upload leaves no file body on the request"
    );

    // The same request goes out again, with the file as its body.
    let again = Scripted::new(vec![head(200)]);
    let client = client_with(again.clone());
    match client.put_object_from_file(&mut request, &path).await {
        Ok(_) => {}
        Err(err) => panic!("the reused request uploaded: {err}"),
    }
    assert_eq!(again.bodies(), vec![b"0123456789".to_vec()]);
}

#[tokio::test]
async fn put_from_file_clears_the_body_when_the_upload_fails() {
    let path = sample_file("failed.bin", b"0123456789");
    let transport = Scripted::new(vec![service_error(503, "ServiceUnavailable")]);
    let client = client_retrying_with(transport.clone(), 1);
    let mut request = put_request("failed.bin");

    let err = match client.put_object_from_file(&mut request, &path).await {
        Ok(_) => panic!("the upload was scripted to fail"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "ServiceUnavailable"
    );
    assert_eq!(transport.bodies(), vec![b"0123456789".to_vec()]);
    assert!(
        request.body.is_none(),
        "a failed upload leaves no file body behind"
    );
}

#[tokio::test]
async fn put_from_file_reads_the_file_again_on_a_retry() {
    // Above the chunk size: an attempt hands over several chunks.
    let content: Vec<u8> = (0..2 * 64 * 1024 + 7).map(|i| (i % 251) as u8).collect();
    let path = sample_file("retried.bin", &content);
    let transport = Scripted::new(vec![
        service_error(503, "ServiceUnavailable"),
        head(200),
        service_error(503, "ServiceUnavailable"),
        service_error(503, "ServiceUnavailable"),
        service_error(503, "ServiceUnavailable"),
    ]);
    let client = client_retrying_with(transport.clone(), 3);
    let mut request = put_request("retried.bin");

    let result = client
        .put_object_from_file(&mut request, &path)
        .await
        .unwrap();
    assert_eq!(result.status(), 200);

    // The second attempt re-opened the file and read it whole.
    assert_eq!(transport.bodies(), vec![content.clone(), content]);
    assert!(request.body.is_none());

    // A file body is replayable: the retryer keeps it out of the one-shot set.
    let mut request = put_request("retried.bin");
    let err = match client.put_object_from_file(&mut request, &path).await {
        Ok(_) => panic!("the upload was scripted to fail"),
        Err(err) => err,
    };
    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "ServiceUnavailable"
    );
    assert_eq!(
        transport.requests().len(),
        5,
        "the body was sent again rather than reported as unrepeatable"
    );
}

/// A directory of its own for the case that asks.
fn download_dir(case: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("oss_extensions_download.{}", std::process::id()))
        .join(case);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The bytes at `path`, read until two reads a millisecond apart agree.
async fn read_back(path: &std::path::Path) -> Vec<u8> {
    let mut last: Vec<u8> = Vec::new();
    for _ in 0..20 {
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        let bytes = tokio::fs::read(path).await.unwrap();
        if bytes == last {
            return bytes;
        }
        last = bytes;
    }
    last
}

fn get_request(key: &str) -> GetObjectRequest {
    GetObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some(key.to_string()),
        ..Default::default()
    }
}

#[tokio::test]
async fn get_to_file_writes_the_object_and_leaves_the_request_alone() {
    let path = download_dir("whole").join("object.bin");
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
        vec![Chunk::bytes(b"012345"), Chunk::bytes(b"6789")],
    )]);
    let client = client_with(transport.clone());
    let mut request = get_request("whole.bin");

    client
        .get_object_to_file(&mut request, &path)
        .await
        .unwrap();

    assert_eq!(read_back(&path).await, b"0123456789");
    assert_eq!(
        transport.requests(),
        vec!["GET https://bucket.oss-cn-hangzhou.aliyuncs.com/whole.bin"]
    );
    assert_eq!(
        transport.ranges(),
        vec![None],
        "the download asked for the whole object"
    );
    assert!(
        request.range.is_none()
            && request.range_behavior.is_none()
            && request.if_match.is_none()
            && request.version_id.is_none()
            && request.get_headers().is_empty(),
        "the fields the resumes carried are put back"
    );
}

#[tokio::test]
async fn get_to_file_replaces_the_target_with_an_empty_object() {
    let dir = download_dir("empty");
    let path = dir.join("object.bin");
    std::fs::write(&path, b"previous").unwrap();
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("Content-Length", "0".into()), ("ETag", "\"etag\"".into())],
        vec![],
    )]);
    let client = client_with(transport.clone());

    client
        .get_object_to_file(&mut get_request("empty.bin"), &path)
        .await
        .unwrap();

    assert_eq!(read_back(&path).await, b"");
}

#[tokio::test]
async fn get_to_file_asks_for_the_bytes_the_file_lacks() {
    let dir = download_dir("resumed-by-etag");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"012345"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "4".into()),
                ("Content-Range", "bytes 6-9/10".into()),
                ("ETag", "\"etag\"".into()),
            ],
            vec![Chunk::bytes(b"6789")],
        ),
    ]);
    let client = client_with(transport.clone());

    client
        .get_object_to_file(&mut get_request("resumed.bin"), &path)
        .await
        .unwrap();

    assert_eq!(read_back(&path).await, b"0123456789");
    assert_eq!(
        transport.ranges(),
        vec![None, Some("bytes=6-".to_string())],
        "the second request asked for the bytes the file still lacked"
    );
    assert_eq!(
        transport.matches(),
        vec![None, None],
        "the second request states no condition of its own"
    );
    assert_eq!(
        transport.behaviors(),
        vec![Some("standard".to_string()), Some("standard".to_string()),],
        "both requests ask in the standard range behavior"
    );
}

#[tokio::test]
async fn get_to_file_refuses_a_resume_that_states_another_object() {
    // The ETag says another object answers the resume.
    let dir = download_dir("resumed-other-object");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"012345"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "4".into()),
                ("Content-Range", "bytes 6-9/10".into()),
                ("ETag", "\"other\"".into()),
            ],
            vec![Chunk::bytes(b"6789")],
        ),
    ]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("moved.bin"), &path)
        .await
    {
        Ok(_) => panic!("the download took in a body of another object"),
        Err(err) => err,
    };

    let io_error = err.downcast_ref::<io::Error>().unwrap();
    assert_eq!(io_error.kind(), io::ErrorKind::InvalidData);
    assert!(
        io_error.to_string().contains("\"other\""),
        "the ETag it met is what the failure names: {io_error}"
    );
    assert_eq!(
        transport.requests().len(),
        2,
        "the object is not asked for a third time"
    );
    assert_eq!(
        read_back(&path).await,
        b"012345",
        "the body of another object added nothing to the file"
    );
}

#[tokio::test]
async fn get_to_file_refuses_a_resume_that_starts_elsewhere() {
    let dir = download_dir("resume-other-start");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"01234"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "10".into()),
                ("Content-Range", "bytes 0-9/10".into()),
                ("ETag", "\"etag\"".into()),
            ],
            vec![Chunk::bytes(b"0123456789")],
        ),
    ]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("moved.bin"), &path)
        .await
    {
        Ok(_) => panic!("the download took in a stretch it did not ask for"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        transport.ranges(),
        vec![None, Some("bytes=5-".to_string())],
        "the stretch that overlaps the file was not appended"
    );
    assert_eq!(read_back(&path).await, b"01234");
}

#[tokio::test]
async fn get_to_file_refuses_a_resume_that_answers_with_the_whole_object() {
    let dir = download_dir("resume-whole-object");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"01234"), Chunk::broke()],
        ),
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"0123456789")],
        ),
    ]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("whole.bin"), &path)
        .await
    {
        Ok(_) => panic!("the download wrote a body it could not place"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        transport.ranges(),
        vec![None, Some("bytes=5-".to_string())],
        "the whole object was not appended after the first five bytes"
    );
    assert_eq!(
        read_back(&path).await,
        b"01234",
        "the file keeps the stretch it took"
    );
}

#[tokio::test]
async fn get_to_file_reports_a_resume_the_service_refused() {
    // A resume the service refuses: the object is gone, or the range no longer is.
    for (status, code) in [(404u16, "NoSuchKey"), (416, "InvalidRange")] {
        let dir = download_dir(&format!("resume-refused-{status}"));
        let path = dir.join("object.bin");
        let transport = Scripted::new(vec![
            Answer::get(
                200,
                vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
                vec![Chunk::bytes(b"01234"), Chunk::broke()],
            ),
            service_error(status, code),
        ]);
        let client = client_with(transport.clone());

        let err = match client
            .get_object_to_file(&mut get_request("moved.bin"), &path)
            .await
        {
            Ok(_) => panic!("the download wrote a refused object"),
            Err(err) => err,
        };

        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.status_code(), status as i32);
        assert_eq!(service_error.error_code(), code);
        assert_eq!(
            read_back(&path).await,
            b"01234",
            "the refused resume left the stretch it could not finish"
        );
    }
}

#[tokio::test]
async fn get_to_file_keeps_resuming_until_the_object_is_whole() {
    let dir = download_dir("resumes");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"01234"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "5".into()),
                ("Content-Range", "bytes 5-9/10".into()),
            ],
            vec![Chunk::bytes(b"567"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "2".into()),
                ("Content-Range", "bytes 8-9/10".into()),
            ],
            vec![Chunk::bytes(b"89")],
        ),
    ]);
    let client = client_with(transport.clone());

    client
        .get_object_to_file(&mut get_request("broken.bin"), &path)
        .await
        .unwrap();

    assert_eq!(
        transport.ranges(),
        vec![
            None,
            Some("bytes=5-".to_string()),
            Some("bytes=8-".to_string()),
        ],
        "each break was mended by a request for the bytes the file still lacked"
    );
    assert_eq!(
        read_back(&path).await,
        b"0123456789",
        "the file keeps every stretch the resumes delivered"
    );
}

#[tokio::test]
async fn get_to_file_resumes_an_object_that_states_no_etag() {
    let dir = download_dir("no-etag");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into())],
            vec![Chunk::bytes(b"01234"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "5".into()),
                ("Content-Range", "bytes 5-9/10".into()),
            ],
            vec![Chunk::bytes(b"56789")],
        ),
    ]);
    let client = client_with(transport.clone());

    client
        .get_object_to_file(&mut get_request("anonymous.bin"), &path)
        .await
        .unwrap();

    assert_eq!(
        transport.ranges(),
        vec![None, Some("bytes=5-".to_string())],
        "the missing ETag leaves nothing to compare, and the range is asked for anyway"
    );
    assert_eq!(read_back(&path).await, b"0123456789");
}

#[tokio::test]
async fn get_to_file_writes_a_body_that_states_no_length() {
    let dir = download_dir("unstated-length");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("ETag", "\"etag\"".into())],
        vec![Chunk::bytes(b"whatever"), Chunk::bytes(b"arrived")],
    )]);
    let client = client_with(transport.clone());

    client
        .get_object_to_file(&mut get_request("unstated.bin"), &path)
        .await
        .unwrap();

    assert_eq!(read_back(&path).await, b"whateverarrived");
}

#[tokio::test]
async fn get_to_file_reports_a_missing_object() {
    let dir = download_dir("absent");
    let path = dir.join("object.bin");
    std::fs::write(&path, b"previous").unwrap();
    let transport = Scripted::new(vec![service_error(404, "NoSuchKey")]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("absent.bin"), &path)
        .await
    {
        Ok(_) => panic!("the object was scripted to be missing"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "NoSuchKey"
    );
    assert_eq!(
        read_back(&path).await,
        b"",
        "the file was opened, and emptying it is what the download came for"
    );
}

#[tokio::test]
async fn get_to_file_refuses_a_request_that_asks_for_part_of_the_object() {
    let dir = download_dir("partial");
    let path = dir.join("object.bin");

    let mut typed_range = get_request("partial.bin");
    typed_range.range = Some("bytes=0-3".to_string());

    let mut header_range = get_request("partial.bin");
    header_range.set_header("Range", "bytes=0-3");

    let mut behavior = get_request("partial.bin");
    behavior.range_behavior = Some("standard".to_string());

    let mut typed_process = get_request("processed.bin");
    typed_process.process = Some("image/resize,w_100".to_string());

    let mut process_param = get_request("processed.bin");
    process_param.set_parameter("x-oss-process", "image/resize,w_100");

    for mut request in [
        typed_range,
        header_range,
        behavior,
        typed_process,
        process_param,
    ] {
        let transport = Scripted::new(vec![head(200)]);
        let client = client_with(transport.clone());

        let err = match client.get_object_to_file(&mut request, &path).await {
            Ok(_) => panic!("the request states part of the object"),
            Err(err) => err,
        };

        assert_eq!(
            err.downcast_ref::<ClientError>().unwrap().code(),
            "InvalidParameter"
        );
        assert_eq!(transport.requests().len(), 0, "nothing was sent");
    }

    assert!(
        !tokio::fs::try_exists(&path).await.unwrap(),
        "a refused download opens no file"
    );
}

#[tokio::test]
async fn get_to_file_answers_a_behavior_header_the_caller_set_with_its_own() {
    let dir = download_dir("behavior-header");
    let path = dir.join("object.bin");
    let mut request = get_request("whole.bin");
    request.set_header("x-oss-range-behavior", "other");
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
        vec![Chunk::bytes(b"0123456789")],
    )]);
    let client = client_with(transport.clone());

    client
        .get_object_to_file(&mut request, &path)
        .await
        .unwrap();

    assert_eq!(
        transport.behaviors(),
        vec![Some("standard".to_string())],
        "the download's own behavior is what reaches the service"
    );
    assert_eq!(read_back(&path).await, b"0123456789");
    assert!(
        request.get_headers().contains_key("x-oss-range-behavior"),
        "the header the caller set stays on the request"
    );
}

#[tokio::test]
async fn get_to_file_of_a_cancelled_download_leaves_the_bytes_it_wrote() {
    let dir = download_dir("cancelled");
    let path = dir.join("object.bin");
    std::fs::write(&path, b"previous").unwrap();
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"01234"), Chunk::broke()],
        ),
        Answer::get(
            206,
            vec![
                ("Content-Length", "5".into()),
                ("Content-Range", "bytes 5-9/10".into()),
            ],
            vec![Chunk::Stalled],
        ),
    ]);
    let client = client_with(transport.clone());
    let mut request = get_request("stalled.bin");

    // The future is dropped while the resumed body is being read.
    let outcome = tokio::time::timeout(std::time::Duration::from_secs(30), async {
        tokio::select! {
            biased;
            _ = transport.waiting() => {}
            _ = client.get_object_to_file(&mut request, &path) =>
                panic!("the download ended while its body was scripted to hang"),
        }
    })
    .await;
    assert!(
        outcome.is_ok(),
        "the body never reported that it was waiting"
    );

    assert_eq!(read_back(&path).await, b"01234");
    assert!(
        request.range.is_none()
            && request.range_behavior.is_none()
            && request.if_match.is_none()
            && request.version_id.is_none(),
        "the fields the resume carried are put back: {:?}",
        request.range
    );
    assert_eq!(
        transport.ranges(),
        vec![None, Some("bytes=5-".to_string())],
        "the cancelled stretch was the resumed one"
    );
}

#[tokio::test]
async fn get_to_file_reports_a_target_it_cannot_open() {
    let dir = download_dir("blocked");
    let path = dir.join("object.bin");
    std::fs::create_dir(&path).unwrap();
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
        vec![Chunk::bytes(b"0123456789")],
    )]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("blocked.bin"), &path)
        .await
    {
        Ok(_) => panic!("the target is a directory"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::IsADirectory
    );
    assert_eq!(
        transport.requests().len(),
        0,
        "the path is tried before the object is asked for"
    );
    assert_eq!(std::fs::read_dir(&path).unwrap().count(), 0);
}

#[tokio::test]
async fn get_to_file_reports_a_path_that_cannot_hold_the_file() {
    let dir = download_dir("missing-dir");
    let path = dir.join("absent").join("object.bin");
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
        vec![Chunk::bytes(b"0123456789")],
    )]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("missing-dir.bin"), &path)
        .await
    {
        Ok(_) => panic!("the directory the file goes in is not there"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::NotFound
    );
    assert!(
        !tokio::fs::try_exists(path.parent().unwrap()).await.unwrap(),
        "no directory is made on the way"
    );
}

#[tokio::test]
async fn every_request_of_a_download_carries_the_callers_options() {
    let dir = download_dir("options");
    let path = dir.join("object.bin");
    let transport = Scripted::new(vec![
        Answer::get(
            200,
            vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
            vec![Chunk::bytes(b"01234"), Chunk::broke()],
        ),
        service_error(503, "ServiceUnavailable"),
        service_error(503, "ServiceUnavailable"),
    ]);
    // One attempt per request: a second comes only from the options the download got.
    let client = client_retrying_with(transport.clone(), 1);
    let options = OperationOptions::default().with_retry_max_attempts(2);

    let err = match client
        .get_object_to_file_with_options(&mut get_request("options.bin"), &path, options)
        .await
    {
        Ok(_) => panic!("the resume was scripted to fail"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "ServiceUnavailable"
    );
    assert_eq!(
        transport.requests().len(),
        3,
        "the resume was sent, and sent again on the caller's budget"
    );
    assert_eq!(
        read_back(&path).await,
        b"01234",
        "the file holds the stretch the first response delivered"
    );
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn get_to_file_reports_a_write_the_device_refused() {
    let transport = Scripted::new(vec![Answer::get(
        200,
        vec![("Content-Length", "10".into()), ("ETag", "\"etag\"".into())],
        vec![Chunk::bytes(b"0123456789")],
    )]);
    let client = client_with(transport.clone());

    let err = match client
        .get_object_to_file(&mut get_request("small.bin"), "/dev/full")
        .await
    {
        Ok(_) => panic!("the device takes no bytes"),
        Err(err) => err,
    };

    assert_eq!(
        err.downcast_ref::<io::Error>().unwrap().kind(),
        io::ErrorKind::StorageFull
    );
    assert_eq!(
        transport.requests().len(),
        1,
        "the object was asked for once"
    );
}
