//! The extension methods, seen through the public client with a scripted transport.
//!
//! Each case is the answer that decides the wrapper's result: a response that says the
//! object or bucket is there, one that says it is not, one that says something else, and
//! a transport that never answered.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_sdk_rust_v2::{OperationOptions, ServiceError};
use async_trait::async_trait;
use bytes::Bytes;
use http::StatusCode;

/// How the transport answers: a status with a body, or no response at all.
enum Answer {
    Response(u16, String),
    Failure,
}

/// Answers with the scripted responses in order, and records the method and URL of
/// every request -- which is how the wrapper's underlying operation is identified.
struct Scripted {
    answers: Mutex<VecDeque<Answer>>,
    requests: Mutex<Vec<String>>,
}

impl Scripted {
    fn new(answers: Vec<Answer>) -> Arc<Self> {
        Arc::new(Self {
            answers: Mutex::new(answers.into()),
            requests: Mutex::new(Vec::new()),
        })
    }

    /// `METHOD URL` for each request, in order.
    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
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

        match answer {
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
            alibabacloud_oss_sdk_rust_v2::retry::Standard::default()
                .with_max_attempts(attempts)
                // Retrying costs a delay, and these tests count requests rather than wait.
                .with_backoff(Box::new(
                    alibabacloud_oss_sdk_rust_v2::retry::FixedDelayBackoff::new(
                        std::time::Duration::ZERO,
                    ),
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
