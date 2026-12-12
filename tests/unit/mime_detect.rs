//! Content-Type auto-detection, seen through the public client surface.

use std::sync::{Arc, Mutex};

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::client::{Client, PresignOptions};
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    AppendObjectRequest, InitiateMultipartUploadRequest, PutObjectRequest, SealAppendObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use async_trait::async_trait;
use bytes::Bytes;
use http::{HeaderMap, StatusCode};

/// Records the Content-Type of every request it sends, and answers with `body`.
struct RecordingTransport {
    content_types: Mutex<Vec<Option<String>>>,
    body: &'static str,
}

impl RecordingTransport {
    fn new() -> Self {
        Self::with_body("")
    }

    fn with_body(body: &'static str) -> Self {
        Self {
            content_types: Mutex::new(Vec::new()),
            body,
        }
    }

    fn sent_content_types(&self) -> Vec<Option<String>> {
        self.content_types.lock().unwrap().clone()
    }
}

#[async_trait]
impl HttpTransport for RecordingTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        self.content_types.lock().unwrap().push(
            request
                .headers
                .get("content-type")
                .map(|value| value.to_str().unwrap().to_string()),
        );
        Ok(ResponseMessage {
            status: StatusCode::OK,
            headers: HeaderMap::new(),
            body: ResponseBody::Buffered(Bytes::from_static(self.body.as_bytes())),
            request_target: request.request_target(),
        })
    }
}

fn client_with(transport: Arc<RecordingTransport>) -> Client {
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_http_transport(transport);
    Client::new(&config).unwrap()
}

fn put_request(key: &str) -> PutObjectRequest {
    PutObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some(key.to_string()),
        ..Default::default()
    }
}

fn append_request(key: &str) -> AppendObjectRequest {
    AppendObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some(key.to_string()),
        position: Some(0),
        body: Some(RequestBody::from_bytes(Bytes::from_static(b"data"))),
        ..Default::default()
    }
}

#[tokio::test]
async fn put_object_detects_the_content_type_from_its_key() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport.clone());

    client
        .put_object(&put_request("dir/report.pdf"))
        .await
        .unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("application/pdf".to_string())]
    );
}

#[tokio::test]
async fn put_object_detects_the_content_type_of_an_unknown_name() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport.clone());

    client.put_object(&put_request("LICENSE")).await.unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("application/octet-stream".to_string())]
    );
}

#[tokio::test]
async fn put_object_keeps_an_explicit_content_type() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport.clone());

    let request = PutObjectRequest {
        content_type: Some("text/plain".to_string()),
        ..put_request("report.pdf")
    };
    client.put_object(&request).await.unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("text/plain".to_string())]
    );
}

#[tokio::test]
async fn put_object_skips_detection_when_the_feature_is_disabled() {
    let transport = Arc::new(RecordingTransport::new());
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_disable_auto_detect_mime_type(true)
        .with_http_transport(transport.clone());
    let client = Client::new(&config).unwrap();

    client.put_object(&put_request("report.pdf")).await.unwrap();

    assert_eq!(transport.sent_content_types(), vec![None]);
}

#[tokio::test]
async fn initiate_multipart_upload_detects_the_content_type() {
    let transport = Arc::new(RecordingTransport::with_body(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<InitiateMultipartUploadResult>
  <Bucket>bucket</Bucket>
  <Key>video.mp4</Key>
  <UploadId>upload-id</UploadId>
</InitiateMultipartUploadResult>"#,
    ));
    let client = client_with(transport.clone());

    let request = InitiateMultipartUploadRequest {
        bucket: Some("bucket".to_string()),
        key: Some("video.mp4".to_string()),
        ..Default::default()
    };
    client.initiate_multipart_upload(&request).await.unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("video/mp4".to_string())]
    );
}

/// A presigned URL is used by a caller that is free to send, or to omit, a
/// Content-Type, so presigning never adds one on its own.
#[tokio::test]
async fn presign_never_adds_a_content_type() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport);

    let result = client
        .presign(&put_request("report.pdf"), PresignOptions::default())
        .await
        .unwrap();
    assert_eq!(result.signed_headers.get("content-type"), None);

    let result = client
        .presign(
            &PutObjectRequest {
                content_type: Some("application/json".to_string()),
                ..put_request("report.pdf")
            },
            PresignOptions::default(),
        )
        .await
        .unwrap();
    assert_eq!(
        result.signed_headers.get("content-type"),
        Some("application/json")
    );
}

#[tokio::test]
async fn append_object_detects_the_content_type_from_its_key() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport.clone());

    client
        .append_object(&append_request("dir/notes.txt"))
        .await
        .unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("text/plain".to_string())]
    );
}

#[tokio::test]
async fn append_object_keeps_an_explicit_content_type() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport.clone());

    let request = AppendObjectRequest {
        content_type: Some("text/csv".to_string()),
        ..append_request("notes.txt")
    };
    client.append_object(&request).await.unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("text/csv".to_string())]
    );
}

#[tokio::test]
async fn append_object_skips_detection_when_the_feature_is_disabled() {
    let transport = Arc::new(RecordingTransport::new());
    let config = Config::default()
        .with_region("cn-hangzhou")
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new("ak", "sk", &[])))
        .with_disable_auto_detect_mime_type(true)
        .with_http_transport(transport.clone());
    let client = Client::new(&config).unwrap();

    client
        .append_object(&append_request("notes.txt"))
        .await
        .unwrap();

    assert_eq!(transport.sent_content_types(), vec![None]);
}

/// Sealing sends no content to describe, so it states the XML type the operation
/// is documented with rather than one read from the object name.
#[tokio::test]
async fn seal_append_object_states_the_xml_content_type() {
    let transport = Arc::new(RecordingTransport::new());
    let client = client_with(transport.clone());

    let request = SealAppendObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("notes.txt".to_string()),
        position: Some(4),
        ..Default::default()
    };
    client.seal_append_object(&request).await.unwrap();

    assert_eq!(
        transport.sent_content_types(),
        vec![Some("application/xml".to_string())]
    );
}
