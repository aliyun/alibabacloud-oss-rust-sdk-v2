//! Engine-level mock tests: a recording `MockTransport` is injected through
//! `Config::with_http_transport`.

use std::collections::VecDeque;
use std::io;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use base64::Engine;
use bytes::Bytes;
use chrono::{Duration as ChronoDuration, NaiveDateTime, Utc};
use futures_util::StreamExt;
use http::{HeaderMap, HeaderValue, Method, StatusCode};

use super::ClientImpl;
use crate::ByteStream;
use crate::config::Config;
use crate::credential::{
    AnonymousCredentialsProvider, Credentials, CredentialsProvider, StaticCredentialsProvider,
};
use crate::retry::{FixedDelayBackoff, NopRetryer, Standard as StandardRetryer};
use crate::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use crate::{
    ClientError, OPM_STREAM_RESPONSE, OperationInput, OperationOptions, RequestBody,
    ResponseHandler, ServiceError, SignatureVersion, buffered_response_handler,
    sync_response_handler,
};

/// An InvalidAccessKeyId service error body.
const ERROR_XML: &str = r#"<Error>
    <Code>InvalidAccessKeyId</Code>
    <Message>The OSS Access Key Id you provided does not exist in our records.</Message>
    <RequestId>id-1234</RequestId>
    <HostId>oss-cn-hangzhou.aliyuncs.com</HostId>
    <OSSAccessKeyId>ak</OSSAccessKeyId>
    <EC>0002-00000902</EC>
    <RecommendDoc>https://api.aliyun.com/troubleshoot?q=0002-00000902</RecommendDoc>
</Error>"#;

/// A snapshot of one sent request.
struct RecordedRequest {
    method: Method,
    uri: String,
    headers: HeaderMap,
    body_len: Option<u64>,
    stream_response: bool,
    read_write_timeout: Option<Duration>,
    timeout: Option<Duration>,
}

/// Records every request and pops queued responses. An empty queue yields a
/// non-retryable transport error.
struct MockTransport {
    requests: Mutex<Vec<RecordedRequest>>,
    responses: Mutex<VecDeque<ResponseMessage>>,
}

impl MockTransport {
    fn new() -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
            responses: Mutex::new(VecDeque::new()),
        }
    }

    fn push_response(&self, status: StatusCode, request_id: &str, body: &str) {
        let mut headers = HeaderMap::new();
        headers.insert(
            "x-oss-request-id",
            HeaderValue::from_str(request_id).unwrap(),
        );
        self.push(ResponseMessage {
            status,
            headers,
            body: ResponseBody::Buffered(Bytes::from(body.to_string())),
            request_target: String::new(),
        });
    }

    fn push(&self, response: ResponseMessage) {
        self.responses.lock().unwrap().push_back(response);
    }

    fn request_count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

#[async_trait]
impl HttpTransport for MockTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.requests.lock().unwrap().push(RecordedRequest {
            method: request.method.clone(),
            uri: request.uri.to_string(),
            headers: request.headers.clone(),
            body_len: request.body.as_ref().and_then(|b| b.content_length()),
            stream_response: options.stream_response,
            read_write_timeout: options.read_write_timeout,
            timeout: options.timeout,
        });
        let mut response = self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .ok_or_else(|| io::Error::other("mock transport: no response queued"))?;
        response.request_target = request.request_target();
        if !options.stream_response {
            response.body_bytes().await?;
        }
        Ok(response)
    }
}

/// A credentials provider that always fails.
struct FailingCredentialsProvider;

#[async_trait]
impl CredentialsProvider for FailingCredentialsProvider {
    async fn get_credentials(
        &self,
    ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
        Err(io::Error::other("STS token refresh failed: connection timeout").into())
    }
}

fn base_config() -> Config {
    Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(AnonymousCredentialsProvider::new()))
}

fn mock_client(config: Config, mock: Arc<MockTransport>) -> ClientImpl {
    ClientImpl::new(&config.with_http_transport(mock), &[]).unwrap()
}

#[tokio::test]
async fn from_config_uses_the_configured_transport() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "mock-request-id", "object body");
    let config = base_config()
        .with_proxy_host("mailto:invalid")
        .with_http_transport(mock.clone());
    let client = crate::client::Client::from_config(&config);
    let request = crate::models::GetObjectRequest::default()
        .with_bucket("bucket")
        .with_key("key");
    assert!(client.get_object(&request).await.is_ok());
    assert_eq!(mock.request_count(), 1);
}

fn put_bucket_acl_input() -> OperationInput {
    let mut input = OperationInput {
        op_name: "PutBucketAcl".to_string(),
        method: Method::PUT,
        bucket: Some("bucket".to_string()),
        ..Default::default()
    };
    input.headers.insert("x-oss-acl", "private");
    input.headers.insert("Content-Type", "application/xml");
    input.parameters.insert("acl".to_string(), String::new());
    input
}

fn put_object_input() -> OperationInput {
    let mut input = OperationInput {
        op_name: "PutObject".to_string(),
        method: Method::PUT,
        bucket: Some("bucket".to_string()),
        key: Some("123/+%/abc.txt".to_string()),
        ..Default::default()
    };
    input.headers.insert("x-oss-object-acl", "private");
    input.headers.insert("Content-Type", "application/xml");
    input
}

#[tokio::test]
async fn invoke_operation_success() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1234", "");
    let inner = mock_client(base_config(), mock.clone());

    let output = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(mock.request_count(), 1);
    assert_eq!(output.status, 200);
    assert_eq!(output.headers.get("x-oss-request-id"), Some("id-1234"));
    // An empty body leaves the transport's buffered form in place.
    assert!(!output.body.is_stream());

    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests[0].method, Method::PUT);
    assert_eq!(
        requests[0].uri,
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/?acl"
    );
    assert_eq!(
        requests[0]
            .headers
            .get("x-oss-acl")
            .unwrap()
            .to_str()
            .unwrap(),
        "private"
    );
}

#[tokio::test]
async fn invoke_operation_fail() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::FORBIDDEN, "id-12345", ERROR_XML);
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 403);
    assert_eq!(service_error.error_code(), "InvalidAccessKeyId");
    assert_eq!(
        service_error.error_message(),
        "The OSS Access Key Id you provided does not exist in our records."
    );
    // The request id comes from the XML body, not the response header.
    assert_eq!(service_error.request_id(), "id-1234");
    assert_eq!(service_error.ec(), "0002-00000902");
    assert_eq!(
        service_error.request_target(),
        "PUT https://bucket.oss-cn-hangzhou.aliyuncs.com/?acl"
    );
    assert_eq!(
        service_error.headers().get("x-oss-request-id"),
        Some("id-12345")
    );
    // Same case-insensitive lookup as the result models.
    assert_eq!(
        service_error.headers().get("x-oss-request-id"),
        Some("id-12345")
    );
    assert!(String::from_utf8_lossy(service_error.snapshot()).starts_with("<Error>"));
}

/// No region and no endpoint means verification fails before any send.
#[tokio::test]
async fn verify_execute_args_invalid_endpoint() {
    let mock = Arc::new(MockTransport::new());
    let config =
        Config::default().with_credentials_provider(Arc::new(AnonymousCredentialsProvider::new()));
    let inner = mock_client(config, mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "InvalidConfiguration");
    assert_eq!(client_error.message(), "endpoint is not set");
}

#[tokio::test]
async fn verify_execute_args_invalid_method() {
    let mock = Arc::new(MockTransport::new());
    let inner = mock_client(base_config(), mock.clone());

    let mut input = put_bucket_acl_input();
    input.method = Method::from_bytes(b"invalid-method").unwrap();

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "InvalidParameter");
    assert!(client_error.message().contains("input.method"));
}

#[tokio::test]
async fn verify_execute_args_invalid_bucket_name() {
    let mock = Arc::new(MockTransport::new());
    let inner = mock_client(base_config(), mock.clone());

    let mut input = put_bucket_acl_input();
    input.bucket = Some("bucket#123".to_string());

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "InvalidParameter");
    assert!(client_error.message().contains("input.bucket"));
}

/// An empty key is rejected.
#[tokio::test]
async fn verify_execute_args_invalid_object_name() {
    let mock = Arc::new(MockTransport::new());
    let inner = mock_client(base_config(), mock.clone());

    let mut input = put_bucket_acl_input();
    input.op_name = "GetObject".to_string();
    input.method = Method::GET;
    input.key = Some(String::new());

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "InvalidParameter");
    assert!(client_error.message().contains("input.key"));
}

/// A non-digit account id is a deferred configuration error: construction
/// succeeds and every operation fails without sending a request.
#[tokio::test]
async fn verify_execute_args_invalid_account_id() {
    let mock = Arc::new(MockTransport::new());
    let inner = mock_client(base_config().with_account_id("bad-account"), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "IllegalArgument");
    assert_eq!(
        client_error.message(),
        "invalid account id: bad-account, must be pure digits"
    );
}

/// The deferred error also blocks presign, which signs without a transport.
#[tokio::test]
async fn verify_presign_invalid_account_id() {
    let mock = Arc::new(MockTransport::new());
    let inner = mock_client(static_config().with_account_id("bad-account"), mock.clone());

    let err = inner.presign(presign_input(), None).await.unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "IllegalArgument");
    assert_eq!(
        client_error.message(),
        "invalid account id: bad-account, must be pure digits"
    );
}

/// Default 3 attempts, then 4 from the configuration.
#[tokio::test]
async fn config_retry_max_attempts_from_client_options() {
    // Default max attempts is 3.
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 3);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 500);
    assert_eq!(service_error.request_id(), "id-3");

    // Max attempts is 4 from the configuration.
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config().with_retry_max_attempts(4), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 4);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.request_id(), "id-4");
}

#[tokio::test]
async fn config_retry_max_attempts_from_operation_options() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    let opts = OperationOptions::default().with_retry_max_attempts(2);
    let err = inner
        .invoke_operation(put_bucket_acl_input(), opts)
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 2);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.request_id(), "id-2");
}

#[tokio::test]
async fn operation_timeout_reaches_the_transport() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1", "");
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(base_config(), mock.clone());

    let opts = OperationOptions::default().with_timeout(Duration::from_secs(9));
    inner
        .invoke_operation(put_bucket_acl_input(), opts)
        .await
        .unwrap();

    let named = mock.requests.lock().unwrap()[0].timeout;
    assert_eq!(named, Some(Duration::from_secs(9)));

    // An operation that names no span leaves the transport to its own value.
    inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap();
    let unset = mock.requests.lock().unwrap()[1].timeout;
    assert_eq!(unset, None);
}

/// `timeout_only` reaches the transport as a budget at the top of the range, and an
/// unset flag passes the budget the options carry.
#[tokio::test]
async fn timeout_only_reaches_the_transport() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3"] {
        mock.push_response(StatusCode::OK, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    inner
        .invoke_operation(
            put_bucket_acl_input(),
            OperationOptions::default()
                .with_read_write_timeout(Duration::from_secs(3))
                .with_timeout(Duration::from_secs(30)),
        )
        .await
        .unwrap();
    let recorded = mock.requests.lock().unwrap()[0].read_write_timeout;
    assert_eq!(recorded, Some(Duration::from_secs(3)));

    inner
        .invoke_operation(
            put_bucket_acl_input(),
            OperationOptions::default()
                .with_read_write_timeout(Duration::from_secs(3))
                .with_timeout(Duration::from_secs(30))
                .with_timeout_only(true),
        )
        .await
        .unwrap();
    let sent = mock.requests.lock().unwrap()[1].read_write_timeout;
    assert_eq!(sent, Some(Duration::MAX));
    let named = mock.requests.lock().unwrap()[1].timeout;
    assert_eq!(named, Some(Duration::from_secs(30)));

    // A closed flag with no budget of its own leaves the transport to inherit.
    inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap();
    let inherited = mock.requests.lock().unwrap()[2].read_write_timeout;
    assert_eq!(inherited, None);
}

#[tokio::test]
async fn config_retry_max_attempts_zero_means_no_retry() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    let opts = OperationOptions::default().with_retry_max_attempts(0);
    let err = inner
        .invoke_operation(put_bucket_acl_input(), opts)
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 500);
    assert_eq!(service_error.request_id(), "id-1");
}

#[tokio::test]
async fn config_retry_max_attempts_nop_retryer() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(
        base_config().with_retryer(Arc::new(NopRetryer::new())),
        mock.clone(),
    );

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.request_id(), "id-1");
}

/// A 404 is not retryable.
#[tokio::test]
async fn config_no_retry_error() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::NOT_FOUND, "id-1", "");
    for id in ["id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    assert_eq!(service_error.request_id(), "id-1");
}

/// A replayable body is retried.
#[tokio::test]
async fn config_seekable_stream() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    let mut input = put_object_input();
    input.key = Some("key".to_string());
    input.body = Some(RequestBody::from_string("hello world".to_string()));

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 3);
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests.last().unwrap().body_len, Some(11));
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.request_id(), "id-3");
}

/// A one-shot stream body blocks retrying.
#[tokio::test]
async fn config_no_seekable_stream() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let inner = mock_client(base_config(), mock.clone());

    let mut input = put_object_input();
    input.key = Some("key".to_string());
    input.body = Some(RequestBody::from_stream(
        ByteStream::new(futures_util::stream::iter(vec![Ok(Bytes::from(
            "hello world",
        ))])),
        Some(11),
    ));

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.request_id(), "id-1");
}

/// With a 100ms fixed delay, two retries sleep at least 200ms in total.
#[tokio::test]
async fn check_backoff_sleep_time() {
    let mock = Arc::new(MockTransport::new());
    for id in ["id-1", "id-2", "id-3", "id-4"] {
        mock.push_response(StatusCode::INTERNAL_SERVER_ERROR, id, "");
    }
    let retryer = StandardRetryer::new()
        .with_max_attempts(3)
        .with_backoff(Box::new(FixedDelayBackoff::new(Duration::from_millis(100))));
    let inner = mock_client(base_config().with_retryer(Arc::new(retryer)), mock.clone());

    let start = Instant::now();
    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();
    let elapsed = start.elapsed();

    assert_eq!(mock.request_count(), 3);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.request_id(), "id-3");
    assert!(elapsed >= Duration::from_millis(200));
    assert!(elapsed < Duration::from_secs(2));
}

/// A loopback peer that reads the request head of every connection it accepts and
/// then neither takes the body nor answers, until the test stops it.
fn stalled_upload_peer() -> (
    String,
    Arc<AtomicUsize>,
    Arc<AtomicBool>,
    std::thread::JoinHandle<Vec<String>>,
) {
    use std::io::{ErrorKind, Read};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let addr = listener.local_addr().expect("listener address").to_string();
    listener
        .set_nonblocking(true)
        .expect("nonblocking listener");
    let accepted = Arc::new(AtomicUsize::new(0));
    let counted = accepted.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();

    let server = std::thread::spawn(move || {
        let mut heads = Vec::new();
        // Every connection is held open while the peer stays silent on it.
        let mut held = Vec::new();
        while !stopping.load(Ordering::SeqCst) {
            let (mut socket, _) = match listener.accept() {
                Ok(connection) => connection,
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                }
                Err(err) => panic!("accepted connection: {err}"),
            };
            counted.fetch_add(1, Ordering::SeqCst);
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") && !stopping.load(Ordering::SeqCst) {
                match socket.read(&mut byte) {
                    Ok(1) => head.push(byte[0]),
                    Ok(_) => break,
                    Err(err) if err.kind() == ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    Err(err) => panic!("the end of the request head: {err}"),
                }
            }
            heads.push(String::from_utf8_lossy(&head).to_lowercase());
            held.push(socket);
        }
        drop(held);
        heads
    });

    (addr, accepted, stop, server)
}

/// A client that sends to a silent peer under a small read/write budget.
fn stalling_client(addr: &str) -> ClientImpl {
    ClientImpl::new(
        &base_config()
            .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
            .with_endpoint(&format!("http://{addr}"))
            .with_use_path_style(true)
            .with_retry_max_attempts(3)
            .with_read_write_timeout(Duration::from_millis(200)),
        &[],
    )
    .expect("client from the config")
}

/// An upload watched for a stall is tried again from the top of its body.
#[tokio::test(flavor = "multi_thread")]
async fn config_retries_a_stalled_watched_upload() {
    let (addr, accepted, stop, server) = stalled_upload_peer();
    let inner = stalling_client(&addr);

    let mut input = put_object_input();
    input.key = Some("key".to_string());
    input
        .op_metadata
        .set(crate::OPM_STREAM_REQUEST, Arc::new(true));
    input.body = Some(RequestBody::from_bytes(Bytes::from(vec![
        7u8;
        8 * 1024 * 1024
    ])));

    let started = Instant::now();
    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();
    let elapsed = started.elapsed();
    stop.store(true, Ordering::SeqCst);
    let heads = server.join().expect("the peer read every head");

    assert_eq!(accepted.load(Ordering::SeqCst), 3, "one attempt each");
    assert!(
        elapsed < Duration::from_secs(5),
        "the stalled upload ran on: {elapsed:?}"
    );
    assert_eq!(heads.len(), 3);
    assert!(
        heads
            .iter()
            .all(|head| head.contains("content-length: 8388608")),
        "every attempt states the whole body: {heads:?}"
    );
    let transport_error = err
        .downcast_ref::<crate::TransportError>()
        .expect("a transport error at the top");
    assert_eq!(transport_error.code(), crate::TransportErrorCode::Timeout);
}

/// A one-shot body is not replayed: its stall is the error the caller sees.
#[tokio::test(flavor = "multi_thread")]
async fn config_does_not_retry_a_stalled_one_shot_upload() {
    let (addr, accepted, stop, server) = stalled_upload_peer();
    let inner = stalling_client(&addr);

    let mut input = put_object_input();
    input.key = Some("key".to_string());
    input
        .op_metadata
        .set(crate::OPM_STREAM_REQUEST, Arc::new(true));
    input.body = Some(RequestBody::from_stream(
        ByteStream::new(futures_util::stream::iter(vec![Ok(Bytes::from_static(
            b"first",
        ))])),
        Some(5),
    ));

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();
    stop.store(true, Ordering::SeqCst);
    let heads = server.join().expect("the peer read the head");

    assert_eq!(accepted.load(Ordering::SeqCst), 1);
    assert_eq!(heads.len(), 1);
    assert!(
        err.downcast_ref::<crate::TransportError>()
            .is_some_and(|error| error.code() == crate::TransportErrorCode::Timeout),
        "{err}"
    );
}

/// A small body cut inside the send is tried again, and the attempt that answers
/// whole is the one that returns.
#[tokio::test(flavor = "multi_thread")]
async fn config_retries_a_cut_small_body() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let addr = listener.local_addr().expect("listener address").to_string();
    let server = std::thread::spawn(move || {
        // Every connection is answered on a thread of its own: the peer that holds
        // the first one open does not keep the next one waiting.
        let mut connections = 0;
        let mut peers = Vec::new();
        while connections < 2 {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            connections += 1;
            let first = connections == 1;
            peers.push(std::thread::spawn(move || {
                // Read the request head to its end.
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    socket
                        .read_exact(&mut byte)
                        .expect("the end of the request head");
                    head.push(byte[0]);
                }
                if first {
                    // Three bytes of the hundred the response states, then silence.
                    socket
                        .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nabc")
                        .expect("the response head");
                    socket.flush().ok();
                    std::thread::sleep(Duration::from_millis(600));
                } else {
                    socket
                        .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\n")
                        .expect("the response head");
                    socket.write_all(&[b'a'; 100]).expect("the whole body");
                    socket.flush().ok();
                }
            }));
        }
        for peer in peers {
            peer.join().ok();
        }
        connections
    });

    let inner = stalling_client(&addr);
    let mut input = get_object_input();
    input
        .op_metadata
        .set(crate::OPM_STREAM_RESPONSE, Arc::new(true));

    let output = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .expect("the second attempt answers whole");

    assert_eq!(output.status, 200);
    assert!(
        matches!(output.body, ResponseBody::Buffered(ref bytes) if bytes.len() == 100),
        "the small body did not come back read"
    );
    assert_eq!(
        server.join().expect("the peer answered twice"),
        2,
        "one attempt per connection"
    );
}

/// The V4 Authorization header and the escaped object URL.
#[tokio::test]
async fn config_signer_v4() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1234", "");
    let config = base_config().with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
        "ak",
        "sk",
        &[],
    )));
    let inner = mock_client(config, mock.clone());

    let output = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    assert_eq!(mock.request_count(), 1);
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests[0].method, Method::PUT);
    assert_eq!(
        requests[0].uri,
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/123/%2B%25/abc.txt"
    );
    let date = Utc::now().format("%Y%m%d");
    let auth_prefix = format!(
        "OSS4-HMAC-SHA256 Credential=ak/{}/cn-hangzhou/oss/aliyun_v4_request,Signature=",
        date
    );
    let authorization = requests[0]
        .headers
        .get("Authorization")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(authorization.starts_with(&auth_prefix));
}

/// Asserts the V1 `OSS ak:` Authorization scheme.
#[tokio::test]
async fn config_signer_v1() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1234", "");
    let config = base_config()
        .with_signature_version(SignatureVersion::V1)
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])));
    let inner = mock_client(config, mock.clone());

    inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    let requests = mock.requests.lock().unwrap();
    let authorization = requests[0]
        .headers
        .get("Authorization")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(authorization.starts_with("OSS ak:"));
}

/// No Authorization header is sent.
#[tokio::test]
async fn send_anonymous_request() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1234", "");
    let inner = mock_client(base_config(), mock.clone());

    let output = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    let requests = mock.requests.lock().unwrap();
    assert_eq!(
        requests[0].uri,
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/123/%2B%25/abc.txt"
    );
    assert!(requests[0].headers.get("Authorization").is_none());
}

#[tokio::test]
async fn returns_empty_credentials() {
    let mock = Arc::new(MockTransport::new());
    let config = base_config().with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
        "",
        "",
        &[],
    )));
    let inner = mock_client(config, mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "CredentialsException");
    assert_eq!(client_error.message(), "credentials is empty");
}

/// A credentials fetch failure surfaces as a credentials error before any
/// send.
#[tokio::test]
async fn returns_credentials_with_error() {
    let mock = Arc::new(MockTransport::new());
    let config = base_config().with_credentials_provider(Arc::new(FailingCredentialsProvider));
    let inner = mock_client(config, mock.clone());

    let mut input = put_object_input();
    input.key = Some("key".to_string());

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 0);
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "CredentialsFetchException");
    assert_eq!(client_error.message(), "fetch credentials failed");
}

/// Runs one addressing case and asserts the sent URL.
async fn assert_addressing(config: Config, input: OperationInput, expected_uri: &str) {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1234", "");
    let inner = mock_client(config, mock.clone());

    let output = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    assert_eq!(mock.request_count(), 1);
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests[0].uri, expected_uri);
}

fn addressing_input(
    op_name: &str,
    bucket: Option<&str>,
    key: Option<&str>,
    with_query: bool,
) -> OperationInput {
    let mut input = OperationInput {
        op_name: op_name.to_string(),
        method: Method::GET,
        bucket: bucket.map(|b| b.to_string()),
        key: key.map(|k| k.to_string()),
        ..Default::default()
    };
    input.headers.insert("Content-Type", "application/xml");
    if with_query {
        input
            .parameters
            .insert("key".to_string(), "value".to_string());
    }
    input
}

#[tokio::test]
async fn use_virtual_host_addressing_mode() {
    assert_addressing(
        base_config(),
        addressing_input("ListBuckets", None, None, false),
        "https://oss-cn-hangzhou.aliyuncs.com/",
    )
    .await;
    assert_addressing(
        base_config(),
        addressing_input("ListObjects", Some("bucket"), None, false),
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/",
    )
    .await;
    assert_addressing(
        base_config(),
        addressing_input(
            "GetObject",
            Some("bucket"),
            Some("key-prefix/123.txt"),
            false,
        ),
        "https://bucket.oss-cn-hangzhou.aliyuncs.com/key-prefix/123.txt",
    )
    .await;
}

#[tokio::test]
async fn use_path_addressing_mode() {
    let config = base_config().with_use_path_style(true);
    assert_addressing(
        config.clone(),
        addressing_input("ListBuckets", None, None, true),
        "https://oss-cn-hangzhou.aliyuncs.com/?key=value",
    )
    .await;
    assert_addressing(
        config.clone(),
        addressing_input("ListObjects", Some("my-bucket"), None, true),
        "https://oss-cn-hangzhou.aliyuncs.com/my-bucket/?key=value",
    )
    .await;
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key+123"), true),
        "https://oss-cn-hangzhou.aliyuncs.com/my-bucket/my-key%2B123?key=value",
    )
    .await;
}

/// The bucket never enters the URL; the key does.
#[tokio::test]
async fn use_cname_addressing_mode() {
    let config = base_config()
        .with_use_cname(true)
        .with_endpoint("http://www.cname.com");
    assert_addressing(
        config.clone(),
        addressing_input("ListBuckets", None, None, true),
        "http://www.cname.com/?key=value",
    )
    .await;
    assert_addressing(
        config.clone(),
        addressing_input("ListObjects", Some("my-bucket"), None, true),
        "http://www.cname.com/?key=value",
    )
    .await;
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key+123"), true),
        "http://www.cname.com/my-key%2B123?key=value",
    )
    .await;
}

/// The alias style is agentic-only; a plain client addresses virtual-hosted.
#[tokio::test]
async fn use_alias_style_falls_back_to_virtual_host() {
    let config = base_config().with_use_virtual_hosted_alias(true);
    assert_addressing(
        config.clone(),
        addressing_input("ListBuckets", None, None, true),
        "https://oss-cn-hangzhou.aliyuncs.com/?key=value",
    )
    .await;
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key"), true),
        "https://my-bucket.oss-cn-hangzhou.aliyuncs.com/my-key?key=value",
    )
    .await;
}

/// An IP endpoint forces path style and keeps the port.
#[tokio::test]
async fn use_ip_endpoint() {
    let config = base_config().with_endpoint("http://192.168.1.1:8080");
    assert_addressing(
        config.clone(),
        addressing_input("ListBuckets", None, None, true),
        "http://192.168.1.1:8080/?key=value",
    )
    .await;
    assert_addressing(
        config.clone(),
        addressing_input("ListObjects", Some("my-bucket"), None, true),
        "http://192.168.1.1:8080/my-bucket/?key=value",
    )
    .await;
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key+123"), true),
        "http://192.168.1.1:8080/my-bucket/my-key%2B123?key=value",
    )
    .await;
}

/// A bracketed IPv6 endpoint is an IP endpoint too: path style and the host
/// keeps its brackets.
#[tokio::test]
async fn use_ipv6_endpoint() {
    let config = base_config().with_endpoint("http://[::1]:8080");
    assert_addressing(
        config.clone(),
        addressing_input("ListBuckets", None, None, true),
        "http://[::1]:8080/?key=value",
    )
    .await;
    assert_addressing(
        config.clone(),
        addressing_input("ListObjects", Some("my-bucket"), None, true),
        "http://[::1]:8080/my-bucket/?key=value",
    )
    .await;
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key+123"), true),
        "http://[::1]:8080/my-bucket/my-key%2B123?key=value",
    )
    .await;
}

/// An IPv6 endpoint with no port keeps a bare bracketed host.
#[tokio::test]
async fn use_ipv6_endpoint_without_port() {
    let config = base_config().with_endpoint("https://[2001:db8::1]");
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key"), true),
        "https://[2001:db8::1]/my-bucket/my-key?key=value",
    )
    .await;
}

/// The endpoint's own path, query and fragment are dropped from the request
/// URL.
#[tokio::test]
async fn use_ip_endpoint_with_query() {
    let config = base_config().with_endpoint("http://192.168.1.1:8080/path/?key=123#segment");
    assert_addressing(
        config.clone(),
        addressing_input("ListBuckets", None, None, true),
        "http://192.168.1.1:8080/?key=value",
    )
    .await;
    assert_addressing(
        config.clone(),
        addressing_input("ListObjects", Some("my-bucket"), None, true),
        "http://192.168.1.1:8080/my-bucket/?key=value",
    )
    .await;
    assert_addressing(
        config,
        addressing_input("GetObject", Some("my-bucket"), Some("my-key+123"), true),
        "http://192.168.1.1:8080/my-bucket/my-key%2B123?key=value",
    )
    .await;
}
// ---------------------------------------------------------------------------
// Presign
// ---------------------------------------------------------------------------

fn presign_input() -> OperationInput {
    OperationInput {
        op_name: "GetObject".to_string(),
        method: Method::GET,
        bucket: Some("bucket".to_string()),
        key: Some("key".to_string()),
        ..Default::default()
    }
}

fn static_config() -> Config {
    base_config().with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
        "ak",
        "sk",
        &[],
    )))
}

/// Explicit expiration, V4 query signature, no signed headers.
#[tokio::test]
async fn presign_inner_v4() {
    let expiration = Utc::now() + Duration::from_secs(3600);
    let input = presign_input();
    let inner = mock_client(static_config(), Arc::new(MockTransport::new()));

    let result = inner.presign(input, Some(expiration)).await.unwrap();

    assert_eq!(result.method, Method::GET);
    assert_eq!(result.expiration, Some(expiration));
    assert_eq!(result.signed_headers.len(), 0);

    let url = result.url.as_str();
    assert!(url.contains("https://bucket.oss-cn-hangzhou.aliyuncs.com/key?"));
    let date = Utc::now().format("%Y%m%d");
    assert!(url.contains(&format!(
        "x-oss-credential=ak%2F{}%2Fcn-hangzhou%2Foss%2Faliyun_v4_request",
        date
    )));
    assert!(url.contains(&format!("x-oss-date={}", date)));
    assert!(url.contains("x-oss-signature-version=OSS4-HMAC-SHA256"));
    assert!(url.contains("x-oss-expires=3599") || url.contains("x-oss-expires=3600"));
    assert!(url.contains("x-oss-signature="));
}

/// Content-type, content-md5 and x-oss-* headers are signed; other headers
/// are not. Special characters in the key and query survive percent-encoding.
#[tokio::test]
async fn presign_inner_v4_default_signed_header() {
    let mut input = presign_input();
    input.key = Some("key+123/subdir/1.txt".to_string());
    input.headers.insert("Content-Type", "text");
    input.headers.insert("Content-MD5", "md5-123");
    input.headers.insert("x-oss-meta-key1", "value1");
    input.headers.insert("abc", "abc-value1");
    input.headers.insert("abc-2", "abc-value2");
    input
        .parameters
        .insert("key#?+".to_string(), "value#123/+123".to_string());
    input
        .parameters
        .insert("key".to_string(), "value".to_string());
    let inner = mock_client(static_config(), Arc::new(MockTransport::new()));

    let result = inner.presign(input, None).await.unwrap();

    assert_eq!(result.signed_headers.len(), 3);
    assert_eq!(result.signed_headers.get("content-type"), Some("text"));
    assert_eq!(result.signed_headers.get("content-md5"), Some("md5-123"));
    assert_eq!(result.signed_headers.get("x-oss-meta-key1"), Some("value1"));

    let url = result.url.as_str();
    assert!(url.contains("https://bucket.oss-cn-hangzhou.aliyuncs.com/key%2B123/subdir/1.txt?"));
    assert!(url.contains("key=value"));
    assert!(url.contains("key%23%3F%2B=value%23123%2F%2B123"));
}

/// A presigned URL of an IPv6 endpoint addresses the bucket in the path.
#[tokio::test]
async fn presign_inner_v4_with_ipv6_endpoint() {
    let config = static_config().with_endpoint("http://[::1]:8080");
    let inner = mock_client(config, Arc::new(MockTransport::new()));

    let result = inner.presign(presign_input(), None).await.unwrap();

    assert!(
        result.url.starts_with("http://[::1]:8080/bucket/key?"),
        "{}",
        result.url
    );
    assert!(result.url.contains("x-oss-signature="));
}

/// Configured additional headers join the V4 signed set.
#[tokio::test]
async fn presign_inner_v4_additional_signed_header() {
    let mut input = presign_input();
    input.headers.insert("Content-Type", "text");
    input.headers.insert("Content-MD5", "md5-123");
    input.headers.insert("x-oss-meta-key1", "value1");
    input.headers.insert("abc", "abc-value1");
    let config = static_config().with_additional_headers(vec!["Abc".to_string()]);
    let inner = mock_client(config, Arc::new(MockTransport::new()));

    let result = inner.presign(input, None).await.unwrap();

    assert_eq!(result.signed_headers.len(), 4);
    assert_eq!(result.signed_headers.get("abc"), Some("abc-value1"));
    assert!(result.url.as_str().contains("x-oss-additional-headers=abc"));
}

/// The STS token travels as a query parameter.
#[tokio::test]
async fn presign_inner_v4_token() {
    let config = base_config().with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
        "ak",
        "sk",
        &["token+1"],
    )));
    let inner = mock_client(config, Arc::new(MockTransport::new()));

    let result = inner.presign(presign_input(), None).await.unwrap();

    assert!(
        result
            .url
            .as_str()
            .contains("x-oss-security-token=token%2B1")
    );
}

/// Default expiration: 15 minutes.
#[tokio::test]
async fn presign_inner_v4_default_expiration() {
    let inner = mock_client(static_config(), Arc::new(MockTransport::new()));
    let before = Utc::now();

    let result = inner.presign(presign_input(), None).await.unwrap();

    let expiration = result.expiration.unwrap();
    let expected = before + Duration::from_secs(900);
    assert!((expiration - expected).num_seconds().abs() < 10);
    let url = result.url.as_str();
    assert!(url.contains("x-oss-expires=900") || url.contains("x-oss-expires=899"));
}

/// Presign takes its signing time from the local clock, whatever clock offset the
/// client holds, so the signing time and the expiration stay on one clock.
#[tokio::test]
async fn presign_inner_ignores_the_stored_clock_offset() {
    let inner = mock_client(signed_config(), Arc::new(MockTransport::new()));
    inner.inner_options.set_clock_offset(3600);
    let before = Utc::now();

    let result = inner.presign(presign_input(), None).await.unwrap();

    let value = presign_query(result.url.as_str())
        .into_iter()
        .find_map(|pair| pair.strip_prefix("x-oss-date="))
        .unwrap();
    let signed = NaiveDateTime::parse_from_str(value, "%Y%m%dT%H%M%SZ").unwrap();
    assert!((signed - before.naive_utc()).num_seconds().abs() < 10);
    assert_eq!(
        (result.expiration.unwrap().naive_utc() - signed).num_seconds(),
        900
    );
}

/// OSSAccessKeyId / Expires / Signature query parameters; additional headers
/// do not extend the V1 signed set.
#[tokio::test]
async fn presign_inner_v1() {
    let expiration = Utc::now() + Duration::from_secs(3600);
    let input = presign_input();
    let config = static_config().with_signature_version(SignatureVersion::V1);
    let inner = mock_client(config, Arc::new(MockTransport::new()));

    let result = inner.presign(input, Some(expiration)).await.unwrap();

    assert_eq!(result.method, Method::GET);
    assert_eq!(result.expiration, Some(expiration));
    assert_eq!(result.signed_headers.len(), 0);
    let url = result.url.as_str();
    assert!(url.contains("https://bucket.oss-cn-hangzhou.aliyuncs.com/key?"));
    assert!(url.contains("OSSAccessKeyId=ak"));
    let epoch = expiration.timestamp();
    assert!(url.contains(&format!("Expires={}", epoch)));
    assert!(url.contains("Signature="));

    // Signed headers: content-type / content-md5 / x-oss-* only, even when
    // additional headers are configured (V1 ignores them).
    let mut input = presign_input();
    input.headers.insert("Content-Type", "text");
    input.headers.insert("Content-MD5", "md5-123");
    input.headers.insert("x-oss-meta-key1", "value1");
    input.headers.insert("abc", "abc-value1");
    let config = static_config()
        .with_signature_version(SignatureVersion::V1)
        .with_additional_headers(vec!["Abc".to_string()]);
    let inner = mock_client(config, Arc::new(MockTransport::new()));
    let result = inner.presign(input, None).await.unwrap();
    assert_eq!(result.signed_headers.len(), 3);
    assert!(result.signed_headers.get("abc").is_none());

    // Token case.
    let config = base_config()
        .with_signature_version(SignatureVersion::V1)
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
            "ak",
            "sk",
            &["token+1"],
        )));
    let inner = mock_client(config, Arc::new(MockTransport::new()));
    let result = inner.presign(presign_input(), None).await.unwrap();
    assert!(result.url.as_str().contains("security-token=token%2B1"));
}

/// The query of a URL string, as the raw pairs written on it.
fn presign_query(url: &str) -> Vec<&str> {
    url.split_once('?')
        .map(|(_, query)| query.split('&').collect())
        .unwrap_or_default()
}

/// A request that already carries query parameters keeps each of them once:
/// the authentication parameters are added, not appended over a copy.
#[tokio::test]
async fn presign_inner_query_parameters_appear_once() {
    let mut input = presign_input();
    input
        .parameters
        .insert("versionId".to_string(), "1".to_string());
    input.parameters.insert("acl".to_string(), String::new());

    let inner = mock_client(
        static_config().with_signature_version(SignatureVersion::V1),
        Arc::new(MockTransport::new()),
    );
    let result = inner.presign(input.clone(), None).await.unwrap();
    let pairs = presign_query(result.url.as_str());
    assert_eq!(pairs.len(), 5, "url: {}", result.url);
    for key in [
        "versionId=1",
        "acl",
        "OSSAccessKeyId=ak",
        "Expires=",
        "Signature=",
    ] {
        assert_eq!(
            pairs.iter().filter(|pair| pair.starts_with(key)).count(),
            1,
            "key {} in url: {}",
            key,
            result.url
        );
    }

    let inner = mock_client(static_config(), Arc::new(MockTransport::new()));
    let result = inner.presign(input, None).await.unwrap();
    let pairs = presign_query(result.url.as_str());
    assert_eq!(pairs.len(), 7, "url: {}", result.url);
    for key in [
        "versionId=1",
        "acl",
        "x-oss-credential=",
        "x-oss-date=",
        "x-oss-expires=",
        "x-oss-signature-version=",
        "x-oss-signature=",
    ] {
        assert_eq!(
            pairs.iter().filter(|pair| pair.starts_with(key)).count(),
            1,
            "key {} in url: {}",
            key,
            result.url
        );
    }
}

/// The V1 default expiration.
#[tokio::test]
async fn presign_inner_v1_default_expiration() {
    let config = static_config().with_signature_version(SignatureVersion::V1);
    let inner = mock_client(config, Arc::new(MockTransport::new()));
    let before = Utc::now();

    let result = inner.presign(presign_input(), None).await.unwrap();

    let expiration = result.expiration.unwrap();
    let expected = before + Duration::from_secs(900);
    assert!((expiration - expected).num_seconds().abs() < 10);
}

/// Empty credentials and a null credentials provider are rejected before any
/// URL is produced.
#[tokio::test]
async fn presign_misc() {
    let config = base_config().with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
        "",
        "",
        &[],
    )));
    let inner = mock_client(config, Arc::new(MockTransport::new()));
    let err = inner.presign(presign_input(), None).await.unwrap_err();
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "CredentialsException");
    assert_eq!(client_error.message(), "credentials is empty");

    // No credentials provider at all.
    let config = Config::default().with_region("cn-hangzhou");
    let inner = mock_client(config, Arc::new(MockTransport::new()));
    let err = inner.presign(presign_input(), None).await.unwrap_err();
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "IllegalArgument");
    assert_eq!(client_error.message(), "Credentials provider is null.");
}

/// V4 presigned URLs are valid for at most 7 days; a past expiration is
/// rejected as well.
#[tokio::test]
async fn presign_v4_expiration_out_of_range() {
    let inner = mock_client(static_config(), Arc::new(MockTransport::new()));

    let err = inner
        .presign(
            presign_input(),
            Some(Utc::now() + Duration::from_secs(7 * 24 * 3600 + 60)),
        )
        .await
        .unwrap_err();
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "InvalidParameter");
    assert_eq!(
        client_error.message(),
        "expiration exceeds the maximum of 7 days for V4 signature"
    );

    let err = inner
        .presign(presign_input(), Some(Utc::now() - Duration::from_secs(60)))
        .await
        .unwrap_err();
    let client_error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(client_error.code(), "InvalidParameter");
    assert_eq!(
        client_error.message(),
        "expiration is before the current time"
    );
}

/// Anonymous credentials presign an unsigned URL.
#[tokio::test]
async fn presign_anonymous() {
    let inner = mock_client(base_config(), Arc::new(MockTransport::new()));

    let result = inner.presign(presign_input(), None).await.unwrap();

    let url = result.url.as_str();
    assert!(url.starts_with("https://bucket.oss-cn-hangzhou.aliyuncs.com/key"));
    assert!(!url.contains("x-oss-signature"));
    assert!(!url.contains("OSSAccessKeyId"));
    assert_eq!(result.expiration, None);
    assert!(result.signed_headers.is_empty());
}

// ---------------------------------------------------------------------------
// Service error parsing
// ---------------------------------------------------------------------------

/// A NoSuchBucket service error body.
const NO_SUCH_BUCKET_XML: &str = r#"<Error>
        <Code>NoSuchBucket</Code>
        <Message>The specified bucket does not exist.</Message>
        <RequestId>5C3D9175B6FC201293AD****</RequestId>
        <HostId>test.oss-cn-hangzhou.aliyuncs.com</HostId>
        <BucketName>test</BucketName>
        <EC>0015-00000101</EC>
    </Error>
    "#;

/// The error fields come from the XML body; the snapshot keeps the raw body.
#[tokio::test]
async fn returns_service_exception_normal() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::NOT_FOUND, "id-12345", NO_SUCH_BUCKET_XML);
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    assert_eq!(service_error.request_id(), "5C3D9175B6FC201293AD****");
    assert_eq!(service_error.error_code(), "NoSuchBucket");
    assert_eq!(
        service_error.error_message(),
        "The specified bucket does not exist."
    );
    assert_eq!(service_error.ec(), "0015-00000101");
    assert_eq!(service_error.snapshot(), NO_SUCH_BUCKET_XML.as_bytes());
}

/// An empty body falls back to the base64-encoded x-oss-err header.
#[tokio::test]
async fn returns_service_exception_in_header() {
    let mock = Arc::new(MockTransport::new());
    let mut headers = HeaderMap::new();
    headers.insert(
        "x-oss-request-id",
        HeaderValue::from_static("5C3D9175B6FC201293AD****"),
    );
    headers.insert("Content-Type", HeaderValue::from_static("application/xml"));
    headers.insert(
        "Date",
        HeaderValue::from_static("Fri, 24 Feb 2017 03:15:40 GMT"),
    );
    headers.insert(
        "x-oss-err",
        HeaderValue::from_str(
            &base64::engine::general_purpose::STANDARD.encode(NO_SUCH_BUCKET_XML),
        )
        .unwrap(),
    );
    mock.push(ResponseMessage {
        status: StatusCode::NOT_FOUND,
        headers,
        body: ResponseBody::Buffered(Bytes::new()),
        request_target: String::new(),
    });
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    assert_eq!(service_error.request_id(), "5C3D9175B6FC201293AD****");
    assert_eq!(service_error.error_code(), "NoSuchBucket");
    assert_eq!(
        service_error.error_message(),
        "The specified bucket does not exist."
    );
    assert_eq!(service_error.ec(), "0015-00000101");
    assert_eq!(service_error.snapshot(), NO_SUCH_BUCKET_XML.as_bytes());
}

/// BadErrorResponse / "Empty body", request id from the response header.
#[tokio::test]
async fn returns_service_exception_empty_body() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::NOT_FOUND, "id-12345", "");
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    assert_eq!(service_error.request_id(), "id-12345");
    assert_eq!(service_error.error_code(), "BadErrorResponse");
    assert_eq!(service_error.error_message(), "Empty body");
    assert!(service_error.ec().is_empty());
    assert!(service_error.snapshot().is_empty());
}

/// A root node other than Error is a ParseXMLError.
#[tokio::test]
async fn returns_service_exception_not_error_format() {
    let body = NO_SUCH_BUCKET_XML
        .replace("<Error>", "<NotError>")
        .replace("</Error>", "</NotError>");
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::NOT_FOUND, "id-12345", &body);
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    assert_eq!(service_error.request_id(), "id-12345");
    assert_eq!(service_error.error_code(), "ParseXMLError");
    assert!(
        service_error
            .error_message()
            .starts_with("Xml format invalid, root node name is not Error. the content")
    );
    assert!(service_error.ec().is_empty());
    assert!(String::from_utf8_lossy(service_error.snapshot()).starts_with("<NotError>"));
}

/// Leading garbage before the root node is still a ParseXMLError.
#[tokio::test]
async fn returns_service_exception_not_xml_format() {
    let body = format!(
        "NotError \n{}",
        NO_SUCH_BUCKET_XML
            .replace("<Error>", "<NotError>")
            .replace("</Error>", "</NotError>")
    );
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::NOT_FOUND, "id-12345", &body);
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.error_code(), "ParseXMLError");
    assert!(
        service_error
            .error_message()
            .starts_with("Xml format invalid, root node name is not Error. the content")
    );
    assert!(String::from_utf8_lossy(service_error.snapshot()).starts_with("NotError \n"));
}

/// An InnerError subtree is ignored; the known fields still parse.
#[tokio::test]
async fn returns_service_exception_complex_error_format() {
    let body = NO_SUCH_BUCKET_XML.replace(
        "<EC>",
        "<InnerError>\n            <Field1>filed-1-value</Field1>\n            <Field2>filed-2-value</Field2>\n        </InnerError>\n        <EC>",
    );
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::NOT_FOUND, "id-12345", &body);
    let inner = mock_client(base_config(), mock.clone());

    let err = inner
        .invoke_operation(put_bucket_acl_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 404);
    assert_eq!(service_error.request_id(), "5C3D9175B6FC201293AD****");
    assert_eq!(service_error.error_code(), "NoSuchBucket");
    assert_eq!(
        service_error.error_message(),
        "The specified bucket does not exist."
    );
    assert_eq!(service_error.ec(), "0015-00000101");
    assert_eq!(service_error.snapshot(), body.as_bytes());
}

// ---------------------------------------------------------------------------
// Response handlers
// ---------------------------------------------------------------------------

/// Error responses become ServiceError.
#[tokio::test]
async fn pre_post_service_error_error_still_parsed() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::FORBIDDEN, "id-12345", ERROR_XML);
    let inner = mock_client(base_config(), mock.clone());

    let mut input = OperationInput {
        op_name: "PutBucketAcl".to_string(),
        method: Method::PUT,
        bucket: Some("bucket".to_string()),
        ..Default::default()
    };
    input.headers.insert("x-oss-acl", "private");

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 403);
    assert_eq!(service_error.error_code(), "InvalidAccessKeyId");
    assert_eq!(
        service_error.error_message(),
        "The OSS Access Key Id you provided does not exist in our records."
    );
}

/// User response handlers do not run once the service-error handler produced
/// an error.
#[tokio::test]
async fn pre_post_service_error_success_handlers_blocked_on_error() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::FORBIDDEN, "id-1", ERROR_XML);
    let inner = mock_client(base_config(), mock.clone());

    let called = Arc::new(AtomicBool::new(false));
    let called_clone = called.clone();
    let handlers: Vec<ResponseHandler> = vec![sync_response_handler(move |_| {
        called_clone.store(true, Ordering::SeqCst);
        Ok(())
    })];
    let mut input = put_object_input();
    input
        .op_metadata
        .set("opm-response-handler", Arc::new(handlers));

    let err = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap_err();

    assert!(!called.load(Ordering::SeqCst));
    let service_error = err.downcast_ref::<ServiceError>().unwrap();
    assert_eq!(service_error.status_code(), 403);
}

/// User response handlers run for successful responses.
#[tokio::test]
async fn pre_post_service_error_success_handlers_run_on_2xx() {
    let mock = Arc::new(MockTransport::new());
    mock.push_response(StatusCode::OK, "id-1", "");
    let inner = mock_client(base_config(), mock.clone());

    let called = Arc::new(AtomicBool::new(false));
    let called_clone = called.clone();
    let handlers: Vec<ResponseHandler> = vec![sync_response_handler(move |_| {
        called_clone.store(true, Ordering::SeqCst);
        Ok(())
    })];
    let mut input = put_object_input();
    input
        .op_metadata
        .set("opm-response-handler", Arc::new(handlers));

    let output = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap();

    assert!(called.load(Ordering::SeqCst));
    assert_eq!(output.status, 200);
}

/// Reads a streamed body chunk by chunk, the way a caller of a streaming
/// operation does.
async fn read_streamed(body: ResponseBody) -> Vec<u8> {
    let mut stream = body
        .into_body_stream()
        .expect("a body handed out as a stream");
    let mut data = Vec::new();
    while let Some(chunk) = stream.next().await {
        data.extend_from_slice(&chunk.expect("a chunk"));
    }
    data
}

/// A response whose body is a stream, optionally stating a length.
fn streamed_response(body: &str, content_length: Option<&str>) -> ResponseMessage {
    type BoxError = Box<dyn std::error::Error + Send + Sync>;

    let mut headers = HeaderMap::new();
    headers.insert("x-oss-request-id", HeaderValue::from_static("id-1"));
    if let Some(value) = content_length {
        headers.insert(
            http::header::CONTENT_LENGTH,
            HeaderValue::from_str(value).unwrap(),
        );
    }

    ResponseMessage {
        status: StatusCode::OK,
        headers,
        body: ResponseBody::Stream(crate::BodyStream::new(futures_util::stream::iter(vec![
            Ok::<_, BoxError>(Bytes::from(body.to_string())),
        ]))),
        request_target: String::new(),
    }
}

fn get_object_input() -> OperationInput {
    OperationInput {
        op_name: "GetObject".to_string(),
        method: Method::GET,
        bucket: Some("bucket".to_string()),
        key: Some("key".to_string()),
        ..Default::default()
    }
}

fn list_objects_input() -> OperationInput {
    OperationInput {
        op_name: "ListObjects".to_string(),
        method: Method::GET,
        bucket: Some("bucket".to_string()),
        ..Default::default()
    }
}

/// An operation without the streaming marker asks the transport for a
/// completed body.
#[tokio::test]
async fn invoke_asks_for_a_buffered_body_by_default() {
    let mock = Arc::new(MockTransport::new());
    mock.push(streamed_response("hello", Some("10")));
    let inner = mock_client(base_config(), mock.clone());

    let output = inner
        .invoke_operation(list_objects_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(mock.request_count(), 1);
    assert!(!mock.requests.lock().unwrap()[0].stream_response);
    assert_eq!(output.body.into_bytes().await.unwrap().to_vec(), b"hello");
}

/// An operation marked as streaming asks for a streamed body. The caller reads
/// what arrived, and no retry happens.
#[tokio::test]
async fn stream_response_operation_is_not_buffered() {
    let mock = Arc::new(MockTransport::new());
    mock.push(streamed_response("hello", Some("10")));
    let inner = mock_client(base_config(), mock.clone());

    let mut input = get_object_input();
    input.op_metadata.set(OPM_STREAM_RESPONSE, Arc::new(true));
    let output = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(mock.request_count(), 1);
    assert!(mock.requests.lock().unwrap()[0].stream_response);
    assert_eq!(read_streamed(output.body).await, b"hello");
}

/// The buffered handler mounted on a streaming operation reads the body inside
/// the retry loop. A truncated one is retried.
#[tokio::test]
async fn mounted_buffered_handler_retries_a_truncated_body() {
    let mock = Arc::new(MockTransport::new());
    mock.push(streamed_response("hello", Some("10")));
    mock.push(streamed_response("hello world", Some("11")));
    let inner = mock_client(base_config(), mock.clone());

    let mut input = get_object_input();
    input.op_metadata.set(OPM_STREAM_RESPONSE, Arc::new(true));
    input.op_metadata.set(
        "opm-response-handler",
        Arc::new(vec![buffered_response_handler()]),
    );
    let output = inner
        .invoke_operation(input, OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(mock.request_count(), 2);
    assert_eq!(read_streamed(output.body).await, b"hello world");
}

// ---------------------------------------------------------------------------
// Clock skew correction
// ---------------------------------------------------------------------------

/// A client that signs: the anonymous provider leaves no `x-oss-date` behind.
fn signed_config() -> Config {
    Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
}

/// Pushes an error response. `date_offset` puts the `Date` header that many
/// seconds from the local time, and 0 leaves the header out.
fn push_error_response(
    mock: &Arc<MockTransport>,
    status: StatusCode,
    body: &str,
    date_offset: i64,
) {
    let mut headers = HeaderMap::new();
    headers.insert("x-oss-request-id", HeaderValue::from_static("id-skew"));
    if date_offset != 0 {
        let server_time = Utc::now() + ChronoDuration::seconds(date_offset);
        headers.insert(
            "date",
            HeaderValue::from_str(&crate::utils::format_http_date(&server_time)).unwrap(),
        );
    }
    mock.push(ResponseMessage {
        status,
        headers,
        body: ResponseBody::Buffered(Bytes::from(body.to_string())),
        request_target: String::new(),
    });
}

fn skew_body(code: &str, message: &str) -> String {
    format!("<Error><Code>{code}</Code><Message>{message}</Message></Error>")
}

/// The signing time the sent request carries.
fn signed_time(request: &RecordedRequest) -> i64 {
    NaiveDateTime::parse_from_str(
        request.headers.get("x-oss-date").unwrap().to_str().unwrap(),
        "%Y%m%dT%H%M%SZ",
    )
    .unwrap()
    .and_utc()
    .timestamp()
}

/// A clock skew error is corrected and the attempt is retried with the
/// corrected time.
#[tokio::test]
async fn corrects_clock_skew_and_retries_the_attempt() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("RequestTimeTooSkewed", "the skew is too large"),
        3600,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    let output = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    assert_eq!(mock.request_count(), 2);
    let requests = mock.requests.lock().unwrap();
    let now = Utc::now().timestamp();
    assert!((signed_time(&requests[0]) - now).abs() < 60);
    assert!((signed_time(&requests[1]) - (now + 3600)).abs() < 60);
    assert!((inner.inner_options.clock_offset() - 3600).abs() < 60);
}

/// The `ServerTime` element carries the server time when there is no Date
/// header.
#[tokio::test]
async fn corrects_clock_skew_from_the_server_time_element() {
    let mock = Arc::new(MockTransport::new());
    let server_time = (Utc::now() + ChronoDuration::seconds(7200))
        .format("%Y-%m-%dT%H:%M:%S.000Z")
        .to_string();
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &format!(
            "<Error><Code>RequestTimeTooSkewed</Code><ServerTime>{server_time}</ServerTime></Error>"
        ),
        0,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    let output = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    assert_eq!(mock.request_count(), 2);
    let requests = mock.requests.lock().unwrap();
    let now = Utc::now().timestamp();
    assert!((signed_time(&requests[1]) - (now + 7200)).abs() < 60);
}

/// A 400 signing-date error outside the accepted window is a clock skew.
#[tokio::test]
async fn corrects_a_large_sign_date_error() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::BAD_REQUEST,
        &skew_body(
            "InvalidArgument",
            "Invalid signing date in Authorization header.",
        ),
        1000,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    let output = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    assert_eq!(mock.request_count(), 2);
    assert!((inner.inner_options.clock_offset() - 1000).abs() < 60);
}

/// A 400 signing-date error inside the accepted window is not a clock skew.
#[tokio::test]
async fn keeps_a_small_sign_date_error() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::BAD_REQUEST,
        &skew_body(
            "InvalidArgument",
            "Invalid signing date in Authorization header.",
        ),
        300,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    let err = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "InvalidArgument"
    );
    assert_eq!(inner.inner_options.clock_offset(), 0);
}

/// A clock skew error of another kind is left to the retryer.
#[tokio::test]
async fn keeps_a_service_error_that_is_not_clock_skew() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("AccessDenied", "access denied"),
        3600,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    let err = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "AccessDenied"
    );
}

/// The correction can be turned off.
#[tokio::test]
async fn keeps_the_clock_when_correction_is_disabled() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("RequestTimeTooSkewed", "the skew is too large"),
        3600,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(
        signed_config().with_disable_clock_skew_correction(true),
        mock.clone(),
    );

    let err = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 1);
    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "RequestTimeTooSkewed"
    );
    assert_eq!(inner.inner_options.clock_offset(), 0);
}

/// The offset measured by an operation that ends in error is published.
#[tokio::test]
async fn publishes_the_offset_of_a_failed_operation() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("RequestTimeTooSkewed", "the skew is too large"),
        3600,
    );
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("AccessDenied", "access denied"),
        0,
    );
    let inner = mock_client(signed_config(), mock.clone());

    let err = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap_err();

    assert_eq!(mock.request_count(), 2);
    assert_eq!(
        err.downcast_ref::<ServiceError>().unwrap().error_code(),
        "AccessDenied"
    );
    assert!((inner.inner_options.clock_offset() - 3600).abs() < 60);
}

/// The corrected offset is shared by the later operations of the client.
#[tokio::test]
async fn reuses_the_corrected_offset_in_the_next_operation() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("RequestTimeTooSkewed", "the skew is too large"),
        3600,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();
    assert_eq!(mock.request_count(), 2);

    mock.push_response(StatusCode::OK, "id-3", "");
    inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(mock.request_count(), 3);
    let requests = mock.requests.lock().unwrap();
    let now = Utc::now().timestamp();
    assert!((signed_time(&requests[2]) - (now + 3600)).abs() < 60);
}

/// An offset close to the stored one is used by the operation, but is not
/// stored on the client.
#[tokio::test]
async fn uses_a_near_offset_without_storing_it() {
    let mock = Arc::new(MockTransport::new());
    push_error_response(
        &mock,
        StatusCode::FORBIDDEN,
        &skew_body("RequestTimeTooSkewed", "the skew is too large"),
        30,
    );
    mock.push_response(StatusCode::OK, "id-2", "");
    let inner = mock_client(signed_config(), mock.clone());

    let output = inner
        .invoke_operation(put_object_input(), OperationOptions::default())
        .await
        .unwrap();

    assert_eq!(output.status, 200);
    assert_eq!(mock.request_count(), 2);
    let requests = mock.requests.lock().unwrap();
    let now = Utc::now().timestamp();
    assert!((signed_time(&requests[0]) - now).abs() < 10);
    assert!((signed_time(&requests[1]) - (now + 30)).abs() < 10);
    assert_eq!(inner.inner_options.clock_offset(), 0);
}

// ---------------------------------------------------------------------------
// Content-Type auto-detection
// ---------------------------------------------------------------------------

fn mime_input(key: Option<&str>) -> OperationInput {
    OperationInput {
        op_name: "PutObject".to_string(),
        method: Method::PUT,
        bucket: Some("bucket".to_string()),
        key: key.map(str::to_string),
        ..Default::default()
    }
}

/// Detecting a Content-Type needs an object name to read an extension from.
#[test]
fn detect_mime_type_needs_a_key() {
    let inner = mock_client(signed_config(), Arc::new(MockTransport::new()));
    let mut input = mime_input(None);

    inner.detect_mime_type(&mut input);

    assert_eq!(input.headers.get("Content-Type"), None);
}

/// A Content-Type that is already set keeps its value.
#[test]
fn detect_mime_type_keeps_the_present_content_type() {
    let inner = mock_client(signed_config(), Arc::new(MockTransport::new()));
    let mut input = mime_input(Some("a.pdf"));
    input.headers.insert("content-Type", "text/plain");

    inner.detect_mime_type(&mut input);

    assert_eq!(input.headers.get("Content-Type"), Some("text/plain"));
}
