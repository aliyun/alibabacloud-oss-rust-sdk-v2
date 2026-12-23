//! The extension methods, seen through the public client with a scripted transport.
//!
//! Each case is the answer that decides the wrapper's result: a response that says the
//! object or bucket is there, one that says it is not, one that says something else, and
//! a transport that never answered. The file-backed wrapper is read the same way, and the
//! state it leaves the request in is part of every case.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_v2::models::PutObjectRequest;
use alibabacloud_oss_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_v2::{ClientError, OperationOptions, RequestBody, ServiceError};
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::TryStreamExt;
use http::StatusCode;

/// How the transport answers: a status with a body, no response at all, or none ever.
enum Answer {
    Response(u16, String),
    Failure,
    /// Stays pending until the send is cancelled, as an outer `select!` leaves it.
    Pending,
}

/// Answers with the scripted responses in order, and records the method and URL of
/// every request -- which is how the wrapper's underlying operation is identified --
/// along with the bytes each request body yields. A send that never answers says so once
/// it is parked, which is when a test means its cancellation to land.
struct Scripted {
    answers: Mutex<VecDeque<Answer>>,
    requests: Mutex<Vec<String>>,
    bodies: Mutex<Vec<Vec<u8>>>,
    parked: tokio::sync::Notify,
}

impl Scripted {
    fn new(answers: Vec<Answer>) -> Arc<Self> {
        Arc::new(Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
            bodies: Mutex::new(Vec::new()),
            parked: tokio::sync::Notify::new(),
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

    /// Resolves once a send has read its request body and stopped answering. The notice is
    /// a permit rather than a wake-up, which is what lets a test cancel mid-send without
    /// knowing how far the request had got.
    async fn waiting(&self) {
        self.parked.notified().await;
    }
}

#[async_trait]
impl HttpTransport for Scripted {
    async fn send(
        &self,
        request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.requests
            .lock()
            .unwrap()
            .push(format!("{} {}", request.method, request.uri));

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
        }
    }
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
