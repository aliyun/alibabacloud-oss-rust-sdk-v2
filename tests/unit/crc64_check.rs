//! Upload CRC64 checks and progress reporting, seen through the public client.

use std::sync::{Arc, Mutex};

use alibabacloud_oss_sdk_rust_v2::ClientError;
use alibabacloud_oss_sdk_rust_v2::ProgressCallback;
use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    AppendObjectRequest, PutObjectRequest, UploadPartRequest,
};
use alibabacloud_oss_sdk_rust_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_sdk_rust_v2::utils::calc_crc64;
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::StreamExt;
use http::{HeaderMap, StatusCode};

const CHUNK: usize = 64 * 1024;

/// Reads the whole body of every attempt, then states the CRC64 of the bytes it
/// read unless `stated_crc` overrides it or `omits_crc` drops the header.
/// `fails_first` answers the first attempt with the given status.
struct EchoTransport {
    stated_crc: Option<String>,
    omits_crc: bool,
    fails_first: Option<StatusCode>,
    attempts: Mutex<Vec<Vec<u8>>>,
}

impl Default for EchoTransport {
    fn default() -> Self {
        Self {
            stated_crc: None,
            omits_crc: false,
            fails_first: None,
            attempts: Mutex::new(Vec::new()),
        }
    }
}

impl EchoTransport {
    /// Answers with the CRC64 of what it read.
    fn new() -> Self {
        Self::default()
    }

    /// Answers with `crc` as the CRC64 of the received body.
    fn with_crc(crc: &str) -> Self {
        Self {
            stated_crc: Some(crc.to_string()),
            ..Default::default()
        }
    }

    fn without_crc() -> Self {
        Self {
            omits_crc: true,
            ..Default::default()
        }
    }

    fn failing_first(status: StatusCode) -> Self {
        Self {
            fails_first: Some(status),
            ..Default::default()
        }
    }

    /// The body of each attempt, in order.
    fn sent(&self) -> Vec<Vec<u8>> {
        self.attempts.lock().unwrap().clone()
    }
}

#[async_trait]
impl HttpTransport for EchoTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut received = Vec::new();
        if let Some(body) = request.body.as_ref() {
            let mut stream = body.span_source();
            while let Some(chunk) = stream.next().await {
                received.extend_from_slice(&chunk?);
            }
        }

        let attempt = {
            let mut attempts = self.attempts.lock().unwrap();
            attempts.push(received.clone());
            attempts.len()
        };
        let mut headers = HeaderMap::new();
        headers.insert("ETag", "\"etag\"".parse().unwrap());
        if !self.omits_crc {
            let crc = match &self.stated_crc {
                Some(value) => value.clone(),
                None => calc_crc64(0, &received).to_string(),
            };
            headers.insert("x-oss-hash-crc64ecma", crc.parse().unwrap());
        }
        let status = if attempt == 1 {
            self.fails_first.unwrap_or(StatusCode::OK)
        } else {
            StatusCode::OK
        };

        Ok(ResponseMessage {
            status,
            headers,
            body: ResponseBody::Buffered(Bytes::new()),
            request_target: request.request_target(),
        })
    }
}

fn client_with(transport: Arc<EchoTransport>) -> Client {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_retry_max_attempts(2)
        .with_http_transport(transport);
    Client::new(&config).unwrap()
}

fn client_without_the_feature(transport: Arc<EchoTransport>) -> Client {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_disable_upload_crc64_check(true)
        .with_http_transport(transport);
    Client::new(&config).unwrap()
}

fn data(size: usize) -> Bytes {
    (0..size)
        .map(|i| (i % 251) as u8)
        .collect::<Vec<u8>>()
        .into()
}

/// The message of a failed operation.
fn failure<T>(result: Result<T, Box<dyn std::error::Error + Send + Sync>>) -> String {
    match result {
        Ok(_) => panic!("expected the operation to fail"),
        Err(err) => err.to_string(),
    }
}

fn put_request(body: Bytes) -> PutObjectRequest {
    PutObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("object.bin".to_string()),
        body: Some(RequestBody::from_bytes(body)),
        ..Default::default()
    }
}

fn part_request(body: Bytes, progress: Option<ProgressCallback>) -> UploadPartRequest {
    UploadPartRequest {
        bucket: Some("bucket".to_string()),
        key: Some("object.bin".to_string()),
        part_number: Some(1),
        upload_id: Some("upload-id".to_string()),
        body: Some(RequestBody::from_bytes(body)),
        progress,
        ..Default::default()
    }
}

fn append_request(body: Bytes, init_crc: Option<u64>) -> AppendObjectRequest {
    AppendObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("object.bin".to_string()),
        position: Some(0),
        body: Some(RequestBody::from_bytes(body)),
        init_hash_crc64: init_crc,
        ..Default::default()
    }
}

#[tokio::test]
async fn put_object_accepts_a_response_with_the_matching_crc() {
    let transport = Arc::new(EchoTransport::new());
    let client = client_with(transport.clone());
    let body = data(2 * CHUNK + 5);

    client.put_object(&put_request(body.clone())).await.unwrap();

    assert_eq!(transport.sent(), vec![body.to_vec()]);
}

/// A mismatch is retried like a transport error is; every attempt sends the body
/// again and is checked on its own.
#[tokio::test]
async fn put_object_reports_a_mismatched_crc() {
    let body = data(2 * CHUNK + 5);
    let transport = Arc::new(EchoTransport::with_crc("1"));
    let client = client_with(transport.clone());

    let err = failure(client.put_object(&put_request(body.clone())).await);
    assert!(
        err.contains(&format!(
            "crc is inconsistent, client {}, server 1",
            calc_crc64(0, &body)
        )),
        "{err}"
    );
    let sent = transport.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], body.to_vec());
    assert_eq!(sent[1], body.to_vec());
}

/// The failure is reported as a client error that names the mismatch, so a caller
/// can tell it apart from a transport or service failure.
#[tokio::test]
async fn a_crc_failure_is_a_client_error() {
    let client = client_with(Arc::new(EchoTransport::with_crc("1")));

    let err = match client.put_object(&put_request(data(CHUNK + 3))).await {
        Ok(_) => panic!("expected the operation to fail"),
        Err(err) => err,
    };
    let error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(error.code(), "CRCInconsistent");
    assert!(error.message().starts_with("crc is inconsistent, client "));
}

#[tokio::test]
async fn put_object_accepts_a_response_that_states_no_crc() {
    let client = client_with(Arc::new(EchoTransport::without_crc()));

    client.put_object(&put_request(data(10))).await.unwrap();
}

#[tokio::test]
async fn put_object_is_not_checked_when_the_feature_is_disabled() {
    let transport = Arc::new(EchoTransport::with_crc("1"));
    let client = client_without_the_feature(transport.clone());

    client.put_object(&put_request(data(10))).await.unwrap();
    assert_eq!(transport.sent().len(), 1);
}

#[tokio::test]
async fn upload_part_checks_the_crc_of_the_part() {
    let body = data(CHUNK + 7);
    let request = part_request(body.clone(), None);

    client_with(Arc::new(EchoTransport::new()))
        .upload_part(&request)
        .await
        .unwrap();

    let transport = Arc::new(EchoTransport::with_crc("1"));
    let err = failure(client_with(transport).upload_part(&request).await);
    assert!(
        err.contains(&format!(
            "crc is inconsistent, client {}, server 1",
            calc_crc64(0, &body)
        )),
        "{err}"
    );
}

#[tokio::test]
async fn upload_part_reports_the_progress_of_the_part() {
    let seen: Arc<Mutex<Vec<(u64, u64, i64)>>> = Arc::new(Mutex::new(Vec::new()));
    let body = data(CHUNK + 7);
    let request = part_request(
        body.clone(),
        Some(Arc::new({
            let seen = seen.clone();
            move |increment, transferred, total| {
                seen.lock().unwrap().push((increment, transferred, total));
            }
        })),
    );

    client_with(Arc::new(EchoTransport::new()))
        .upload_part(&request)
        .await
        .unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        [
            (CHUNK as u64, CHUNK as u64, body.len() as i64),
            (7, body.len() as u64, body.len() as i64),
        ]
    );
}

/// An interrupted attempt leaves nothing behind: carrying its bytes over would
/// not match what the server saw for the retry.
#[tokio::test]
async fn a_retry_states_the_crc_of_the_whole_retry() {
    let body = data(2 * CHUNK);
    let transport = Arc::new(EchoTransport::failing_first(
        StatusCode::INTERNAL_SERVER_ERROR,
    ));
    let client = client_with(transport.clone());

    client.put_object(&put_request(body.clone())).await.unwrap();

    let sent = transport.sent();
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[0], body.to_vec());
    assert_eq!(sent[1], body.to_vec());
}

#[tokio::test]
async fn put_object_reports_the_progress_of_the_body() {
    let seen: Arc<Mutex<Vec<(u64, u64, i64)>>> = Arc::new(Mutex::new(Vec::new()));
    let body = data(2 * CHUNK + 5);
    let request = PutObjectRequest {
        progress: Some(Arc::new({
            let seen = seen.clone();
            move |increment, transferred, total| {
                seen.lock().unwrap().push((increment, transferred, total));
            }
        })),
        ..put_request(body.clone())
    };

    client_with(Arc::new(EchoTransport::new()))
        .put_object(&request)
        .await
        .unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        [
            (CHUNK as u64, CHUNK as u64, body.len() as i64),
            (CHUNK as u64, 2 * CHUNK as u64, body.len() as i64),
            (5, body.len() as u64, body.len() as i64),
        ]
    );
}

/// The retry starts over, so the bytes it repeats are not counted again until
/// the total passes the highest point of the interrupted attempt.
#[tokio::test]
async fn progress_does_not_report_the_bytes_of_an_interrupted_attempt_again() {
    let seen: Arc<Mutex<Vec<(u64, u64)>>> = Arc::new(Mutex::new(Vec::new()));
    let request = PutObjectRequest {
        progress: Some(Arc::new({
            let seen = seen.clone();
            move |increment, transferred, _total| {
                seen.lock().unwrap().push((increment, transferred));
            }
        })),
        ..put_request(data(CHUNK))
    };

    let transport = Arc::new(EchoTransport::failing_first(
        StatusCode::INTERNAL_SERVER_ERROR,
    ));
    client_with(transport.clone())
        .put_object(&request)
        .await
        .unwrap();

    assert_eq!(transport.sent().len(), 2);
    assert_eq!(*seen.lock().unwrap(), [(CHUNK as u64, CHUNK as u64)]);
}

#[tokio::test]
async fn progress_reports_with_the_crc_check_disabled() {
    let seen: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(Vec::new()));
    let request = PutObjectRequest {
        progress: Some(Arc::new({
            let seen = seen.clone();
            move |_increment, transferred, _total| {
                seen.lock().unwrap().push(transferred);
            }
        })),
        ..put_request(data(10))
    };

    let client = client_without_the_feature(Arc::new(EchoTransport::new()));
    client.put_object(&request).await.unwrap();

    assert_eq!(*seen.lock().unwrap(), [10]);
}

#[tokio::test]
async fn a_request_without_a_body_is_left_alone() {
    let transport = Arc::new(EchoTransport::with_crc("1"));
    let client = client_with(transport.clone());
    let request = PutObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("object.bin".to_string()),
        ..Default::default()
    };

    client.put_object(&request).await.unwrap();

    let sent = transport.sent();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].is_empty());
}

// ===== append_object =====

/// The server states the CRC64 of the whole object, so the check continues from
/// the value the previous append reported instead of from nothing.
#[tokio::test]
async fn append_object_checks_the_crc_of_the_whole_object() {
    let appended = data(11);
    let body = data(7);
    let previous = calc_crc64(0, &appended);
    let whole = calc_crc64(previous, &body);
    let transport = Arc::new(EchoTransport::with_crc(&whole.to_string()));

    client_with(transport.clone())
        .append_object(&append_request(body.clone(), Some(previous)))
        .await
        .unwrap();

    assert_eq!(transport.sent(), vec![body.to_vec()]);
}

/// The same body checked from nothing does not add up to the CRC64 of the whole
/// object, which is what a lost starting value would look like.
#[tokio::test]
async fn append_object_reports_a_crc_that_ignored_the_starting_value() {
    let appended = data(11);
    let body = data(7);
    let previous = calc_crc64(0, &appended);
    let transport = Arc::new(EchoTransport::with_crc(&calc_crc64(0, &body).to_string()));

    let err = failure(
        client_with(transport)
            .append_object(&append_request(body.clone(), Some(previous)))
            .await,
    );
    assert!(
        err.contains(&format!(
            "crc is inconsistent, client {}, server {}",
            calc_crc64(previous, &body),
            calc_crc64(0, &body)
        )),
        "{err}"
    );
}

/// A mismatch is reported once the append is done, and never retried: sending the
/// body again would append it a second time.
#[tokio::test]
async fn append_object_reports_a_mismatched_crc_without_retrying() {
    let body = data(CHUNK + 3);
    let transport = Arc::new(EchoTransport::with_crc("1"));
    let client = client_with(transport.clone());

    let err = match client
        .append_object(&append_request(body.clone(), Some(0)))
        .await
    {
        Ok(_) => panic!("expected the append to fail"),
        Err(err) => err,
    };

    assert_eq!(transport.sent().len(), 1);
    let error = err.downcast_ref::<ClientError>().unwrap();
    assert_eq!(error.code(), "CRCInconsistent");
    assert!(
        error.message().starts_with(&format!(
            "crc is inconsistent, client {}, ",
            calc_crc64(0, &body)
        )),
        "{}",
        error.message()
    );
}

/// A service that states no CRC64 leaves the append accepted, as with a put.
#[tokio::test]
async fn append_object_accepts_a_response_that_states_no_crc() {
    let client = client_with(Arc::new(EchoTransport::without_crc()));

    client
        .append_object(&append_request(data(10), Some(0)))
        .await
        .unwrap();
}

/// Without a starting value there is nothing to continue from, so the CRC64 of
/// the object is not checked and the result states what the server reported.
#[tokio::test]
async fn append_object_is_not_checked_without_a_starting_crc() {
    let transport = Arc::new(EchoTransport::with_crc("1"));
    let client = client_with(transport.clone());
    let request = append_request(data(10), None);

    let result = client.append_object(&request).await.unwrap();

    assert_eq!(transport.sent().len(), 1);
    assert_eq!(result.hash_crc64(), "1");
}

#[tokio::test]
async fn append_object_is_not_checked_when_the_feature_is_disabled() {
    let transport = Arc::new(EchoTransport::with_crc("1"));
    let client = client_without_the_feature(transport.clone());

    client
        .append_object(&append_request(data(10), Some(0)))
        .await
        .unwrap();

    assert_eq!(transport.sent().len(), 1);
}

/// An append that the service rejects is retried as usual; only the CRC64
/// comparison stays out of the retry loop.
#[tokio::test]
async fn append_object_retries_a_service_failure() {
    let body = data(10);
    let transport = Arc::new(EchoTransport::failing_first(
        StatusCode::INTERNAL_SERVER_ERROR,
    ));

    client_with(transport.clone())
        .append_object(&append_request(body.clone(), Some(0)))
        .await
        .unwrap();

    assert_eq!(transport.sent(), vec![body.to_vec(), body.to_vec()]);
}

#[tokio::test]
async fn append_object_reports_the_progress_of_the_body() {
    let seen: Arc<Mutex<Vec<(u64, u64, i64)>>> = Arc::new(Mutex::new(Vec::new()));
    let body = data(2 * CHUNK + 5);
    let request = AppendObjectRequest {
        progress: Some(Arc::new({
            let seen = seen.clone();
            move |increment, transferred, total| {
                seen.lock().unwrap().push((increment, transferred, total));
            }
        })),
        ..append_request(body.clone(), Some(0))
    };

    client_with(Arc::new(EchoTransport::new()))
        .append_object(&request)
        .await
        .unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        [
            (CHUNK as u64, CHUNK as u64, body.len() as i64),
            (CHUNK as u64, 2 * CHUNK as u64, body.len() as i64),
            (5, body.len() as u64, body.len() as i64),
        ]
    );
}
