//! The upload callback parameters and the callback body in the result, seen
//! through the public client.

use std::sync::{Arc, Mutex};

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    CompleteMultipartUpload, CompleteMultipartUploadRequest, Part, PutObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_sdk_rust_v2::utils::calc_crc64;
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::StreamExt;
use http::{HeaderMap, HeaderValue, StatusCode};

const CALLBACK_JSON: &str = "{\"Status\":\"OK\",\"RequestId\":\"6\"}";
const CALLBACK_XML: &str = "<CompleteMultipartUploadResult><Location>http://b.oss.example.com/k</Location>\
                            <Bucket>b</Bucket><Key>k</Key><ETag>\"etag\"</ETag></CompleteMultipartUploadResult>";
const CALLBACK_FAILED: &str = "<Error><Code>CallbackFailed</Code><Message>callback reach failed</Message>\
                              <RequestId>6</RequestId></Error>";

/// Answers every request with its `status` and `body`, keeps the headers it saw, and
/// states the CRC64 of the body it received so the upload check passes.
struct CallbackTransport {
    status: StatusCode,
    body: &'static str,
    sent: Mutex<Vec<HeaderMap>>,
}

impl CallbackTransport {
    fn answering(status: StatusCode, body: &'static str) -> Self {
        Self {
            status,
            body,
            sent: Mutex::new(Vec::new()),
        }
    }

    /// The headers of the request at `index`.
    fn headers_of(&self, index: usize) -> HeaderMap {
        self.sent.lock().unwrap()[index].clone()
    }
}

#[async_trait]
impl HttpTransport for CallbackTransport {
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

        let mut headers = HeaderMap::new();
        headers.insert("ETag", "\"etag\"".parse().unwrap());
        headers.insert(
            "x-oss-hash-crc64ecma",
            calc_crc64(0, &received).to_string().parse().unwrap(),
        );

        self.sent.lock().unwrap().push(request.headers.clone());

        Ok(ResponseMessage {
            status: self.status,
            headers,
            body: ResponseBody::Buffered(Bytes::from_static(self.body.as_bytes())),
            request_target: request.request_target(),
        })
    }
}

fn client_answering(status: StatusCode, body: &'static str) -> (Arc<CallbackTransport>, Client) {
    let transport = Arc::new(CallbackTransport::answering(status, body));
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_http_transport(transport.clone());
    (transport, Client::new(&config).unwrap())
}

fn put_request(callback: Option<&str>, callback_var: Option<&str>) -> PutObjectRequest {
    PutObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("object.bin".to_string()),
        body: Some(RequestBody::from_bytes(Bytes::from_static(b"hello"))),
        callback: callback.map(str::to_string),
        callback_var: callback_var.map(str::to_string),
        ..Default::default()
    }
}

fn complete_request(callback: Option<&str>) -> CompleteMultipartUploadRequest {
    CompleteMultipartUploadRequest {
        bucket: Some("bucket".to_string()),
        key: Some("object.bin".to_string()),
        upload_id: Some("upload-id".to_string()),
        callback: callback.map(str::to_string),
        complete_multipart_upload: Some(CompleteMultipartUpload {
            parts: vec![Part {
                part_number: Some(1),
                etag: Some("\"etag\"".to_string()),
                ..Default::default()
            }],
        }),
        ..Default::default()
    }
}

#[tokio::test]
async fn put_object_sends_the_callback_and_returns_its_body() {
    let (transport, client) = client_answering(StatusCode::OK, CALLBACK_JSON);

    let result = client
        .put_object(&put_request(Some("cb"), Some("cv")))
        .await
        .unwrap();

    assert_eq!(result.callback_result(), Some(CALLBACK_JSON));
    let sent = transport.headers_of(0);
    assert_eq!(
        sent.get("x-oss-callback"),
        Some(&HeaderValue::from_static("cb"))
    );
    assert_eq!(
        sent.get("x-oss-callback-var"),
        Some(&HeaderValue::from_static("cv"))
    );
}

#[tokio::test]
async fn put_object_without_a_callback_returns_no_body() {
    let (transport, client) = client_answering(StatusCode::OK, "");

    let result = client.put_object(&put_request(None, None)).await.unwrap();

    assert_eq!(result.callback_result(), None);
    let sent = transport.headers_of(0);
    assert!(!sent.contains_key("x-oss-callback"));
    assert!(!sent.contains_key("x-oss-callback-var"));
}

#[tokio::test]
async fn complete_multipart_upload_returns_the_callback_body() {
    let (transport, client) = client_answering(StatusCode::OK, CALLBACK_JSON);

    let result = client
        .complete_multipart_upload(&complete_request(Some("cb")))
        .await
        .unwrap();

    assert_eq!(result.callback_result(), Some(CALLBACK_JSON));
    // The callback JSON is not the XML result, so none of it is parsed.
    assert_eq!(result.location(), "");
    assert_eq!(result.etag(), "");
    assert_eq!(
        transport.headers_of(0).get("x-oss-callback"),
        Some(&HeaderValue::from_static("cb"))
    );
}

#[tokio::test]
async fn complete_multipart_upload_parses_the_xml_result_without_a_callback() {
    let (transport, client) = client_answering(StatusCode::OK, CALLBACK_XML);

    let result = client
        .complete_multipart_upload(&complete_request(None))
        .await
        .unwrap();

    assert_eq!(result.callback_result(), None);
    assert_eq!(result.location(), "http://b.oss.example.com/k");
    assert_eq!(result.bucket(), "b");
    assert_eq!(result.key(), "k");
    assert_eq!(result.etag(), "\"etag\"");
    assert!(!transport.headers_of(0).contains_key("x-oss-callback"));
}

/// The switch is the header, not the typed field, so a callback carried by the
/// extension bag reads its body the same way.
#[tokio::test]
async fn a_callback_in_the_extension_bag_switches_the_body() {
    let (transport, client) = client_answering(StatusCode::OK, CALLBACK_JSON);
    let mut request = complete_request(None);
    request.set_header("x-oss-callback", "cb");

    let result = client.complete_multipart_upload(&request).await.unwrap();

    assert_eq!(result.callback_result(), Some(CALLBACK_JSON));
    assert_eq!(
        transport.headers_of(0).get("x-oss-callback"),
        Some(&HeaderValue::from_static("cb"))
    );
}

/// A callback the service could not deliver is answered with 203 and the error it
/// got back, which the caller reads from the callback body.
#[tokio::test]
async fn a_failed_callback_is_reported_through_the_body() {
    let (_transport, client) =
        client_answering(StatusCode::NON_AUTHORITATIVE_INFORMATION, CALLBACK_FAILED);

    let result = client
        .complete_multipart_upload(&complete_request(Some("cb")))
        .await
        .unwrap();

    assert_eq!(result.status(), 203);
    assert_eq!(result.callback_result(), Some(CALLBACK_FAILED));
}
