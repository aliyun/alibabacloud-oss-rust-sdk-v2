//! The agentic client, seen through the public API with a recording transport.
//!
//! The wire shape of each operation is the transform layer's own concern; what is checked
//! here is that a client method reaches the transport with the name this client expands to,
//! the sub-resource that addresses the agentic bucket, and the body the model describes —
//! and that a request the SDK refuses never reaches it.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use alibabacloud_oss_sdk_rust_v2::agentic::{
    AgenticBucketClient, AgenticBucketStatus, CreateAgenticBucketConfiguration,
    CreateAgenticBucketRequest, DeleteAgenticBucketRequest, GetAgenticBucketRequest,
    ListAgenticBucketsRequest, ListBucketSpacesRequest, PutAgenticBucketAclRequest,
    PutAgenticBucketEncryptionRequest, PutAgenticBucketPolicyRequest,
    PutAgenticBucketStatusRequest,
};
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::AnonymousCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::log::LogLevel;
use alibabacloud_oss_sdk_rust_v2::models::{
    ApplyServerSideEncryptionByDefault, ServerSideEncryptionRule,
};
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
use alibabacloud_oss_sdk_rust_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage,
};
use alibabacloud_oss_sdk_rust_v2::{ClientError, OperationOptions, ServiceError};
use async_trait::async_trait;
use bytes::Bytes;
use futures_util::{StreamExt, TryStreamExt};
use http::{HeaderMap, StatusCode};

/// One request as the transport saw it.
struct Sent {
    method: String,
    uri: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Sent {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    fn body_text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Answers with the next scripted status and body, and records every request.
struct Recorder {
    responses: Mutex<VecDeque<(u16, String)>>,
    requests: Mutex<Vec<Sent>>,
}

impl Recorder {
    /// A recorder that answers every request with an empty `200`.
    fn new() -> Arc<Self> {
        Self::with_responses(vec![(200, String::new())])
    }

    fn with_responses(responses: Vec<(u16, String)>) -> Arc<Self> {
        Arc::new(Self {
            responses: Mutex::new(responses.into()),
            requests: Mutex::new(Vec::new()),
        })
    }

    fn sent(&self) -> Vec<Sent> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .map(|request| Sent {
                method: request.method.clone(),
                uri: request.uri.clone(),
                headers: request.headers.clone(),
                body: request.body.clone(),
            })
            .collect()
    }
}

#[async_trait]
impl HttpTransport for Recorder {
    async fn send(
        &self,
        request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut body = Vec::new();
        if let Some(content) = request.body.as_ref() {
            let mut stream = content.span_source();
            while let Some(chunk) = stream.next().await {
                body.extend_from_slice(&chunk?);
            }
        }
        let headers = request
            .headers
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_lowercase(),
                    value.to_str().unwrap_or_default().to_string(),
                )
            })
            .collect();
        self.requests.lock().unwrap().push(Sent {
            method: request.method.as_str().to_string(),
            uri: request.uri.clone(),
            headers,
            body,
        });

        let (status, body) = self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .expect("the client sent more requests than scripted");

        Ok(ResponseMessage {
            status: StatusCode::from_u16(status).unwrap(),
            headers: HeaderMap::new(),
            body: ResponseBody::Buffered(Bytes::from(body)),
            request_target: request.request_target(),
        })
    }
}

fn agentic_client(recorder: Arc<Recorder>) -> AgenticBucketClient {
    let config = Config::new()
        .with_region("cn-hangzhou")
        .with_account_id("1234567890123456")
        .with_credentials_provider(Arc::new(AnonymousCredentialsProvider))
        .with_http_transport(recorder)
        .with_log_level(LogLevel::Off);
    AgenticBucketClient::new(&config).unwrap()
}

/// The host an agentic bucket name expands to.
const PHYSICAL_HOST: &str =
    "my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com";

/// The digests the requests are expected to carry, written out rather than taken from
/// the SDK.
const EMPTY_MD5: &str = "1B2M2Y8AsgTpgAmY7PhCfg==";
const CONFIGURATION_MD5: &str = "Skicbnr3FNPu121m9Nlbuw==";

#[tokio::test]
async fn get_agentic_bucket_addresses_the_physical_host() {
    let recorder = Recorder::with_responses(vec![(
        200,
        "<AgenticBucketInfo><Name>my-agentic-1234567890123456-cn-hangzhou-ab-apsr</Name>\
         <Region>cn-hangzhou</Region><Status>Enabled</Status></AgenticBucketInfo>"
            .to_string(),
    )]);
    let client = agentic_client(recorder.clone());

    let result = client
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert_eq!(request.method, "GET");
    assert_eq!(
        request.uri,
        format!("https://{PHYSICAL_HOST}/?agenticBucket")
    );
    assert_eq!(request.header("content-type"), Some("application/xml"));
    assert_eq!(
        result
            .agentic_bucket_info
            .as_ref()
            .and_then(|info| info.status.as_deref()),
        Some("Enabled")
    );
}

#[tokio::test]
async fn create_agentic_bucket_sends_the_configuration_body() {
    let recorder = Recorder::with_responses(vec![(200, String::new()), (200, String::new())]);
    let client = agentic_client(recorder.clone());
    let body = "<CreateAgenticBucketConfiguration><StorageClass>IA</StorageClass>\
                <DataRedundancyType>ZRS</DataRedundancyType></CreateAgenticBucketConfiguration>";

    client
        .create_agentic_bucket(&CreateAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            create_agentic_bucket_configuration: Some(CreateAgenticBucketConfiguration {
                storage_class: Some("IA".to_string()),
                data_redundancy_type: Some("ZRS".to_string()),
            }),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert_eq!(request.method, "PUT");
    assert_eq!(
        request.uri,
        format!("https://{PHYSICAL_HOST}/?agenticBucket")
    );
    assert_eq!(request.body_text(), body);
    assert_eq!(request.header("content-md5"), Some(CONFIGURATION_MD5));

    // A create that takes the defaults sends no document, and its digest is the empty one.
    client
        .create_agentic_bucket(&CreateAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[1];
    assert!(request.body.is_empty());
    assert_eq!(request.header("content-md5"), Some(EMPTY_MD5));
}

#[tokio::test]
async fn put_agentic_bucket_acl_carries_the_acl_header() {
    let recorder = Recorder::new();
    let client = agentic_client(recorder.clone());

    client
        .put_agentic_bucket_acl(&PutAgenticBucketAclRequest {
            bucket: Some("my-agentic".to_string()),
            acl: Some("private".to_string()),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert_eq!(request.method, "PUT");
    // The agentic sub-resource rides along with the operation's own one; the query is
    // written in name order.
    assert_eq!(
        request.uri,
        format!("https://{PHYSICAL_HOST}/?acl&agenticBucket")
    );
    assert_eq!(request.header("x-oss-acl"), Some("private"));
    assert!(request.body.is_empty());
}

#[tokio::test]
async fn put_agentic_bucket_policy_sends_the_json_document() {
    let recorder = Recorder::new();
    let client = agentic_client(recorder.clone());
    let policy = r#"{"Version":"1","Statement":[]}"#;

    client
        .put_agentic_bucket_policy(&PutAgenticBucketPolicyRequest {
            bucket: Some("my-agentic".to_string()),
            body: Some(policy.to_string()),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert!(request.uri.contains("policy"), "{}", request.uri);
    assert_eq!(request.header("content-type"), Some("application/json"));
    assert_eq!(request.body_text(), policy);
}

#[tokio::test]
async fn put_agentic_bucket_encryption_nests_the_rule() {
    let recorder = Recorder::new();
    let client = agentic_client(recorder.clone());

    client
        .put_agentic_bucket_encryption(&PutAgenticBucketEncryptionRequest {
            bucket: Some("my-agentic".to_string()),
            server_side_encryption_rule: Some(ServerSideEncryptionRule {
                apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                    sse_algorithm: Some("AES256".to_string()),
                    kms_master_key_id: None,
                    kms_data_encryption: None,
                }),
            }),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert!(request.uri.contains("encryption"), "{}", request.uri);
    assert_eq!(
        request.body_text(),
        "<ServerSideEncryptionRule><ApplyServerSideEncryptionByDefault>\
         <SSEAlgorithm>AES256</SSEAlgorithm></ApplyServerSideEncryptionByDefault>\
         </ServerSideEncryptionRule>"
    );
}

#[tokio::test]
async fn delete_agentic_bucket_describes_no_document() {
    let recorder = Recorder::new();
    let client = agentic_client(recorder.clone());

    client
        .delete_agentic_bucket(&DeleteAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert_eq!(request.method, "DELETE");
    assert_eq!(
        request.uri,
        format!("https://{PHYSICAL_HOST}/?agenticBucket")
    );
    // No body: the content type is not XML and the digest is the one of no bytes.
    assert_eq!(
        request.header("content-type"),
        Some("application/octet-stream")
    );
    assert!(request.body.is_empty());
    assert_eq!(request.header("content-md5"), Some(EMPTY_MD5));
}

/// A valued sub-resource rides in the query the same way the empty one does, with the
/// status document as the body.
#[tokio::test]
async fn put_agentic_bucket_status_addresses_the_status_sub_resource() {
    let recorder = Recorder::new();
    let client = agentic_client(recorder.clone());

    client
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some("my-agentic".to_string()),
            agentic_bucket_status: Some(AgenticBucketStatus {
                status: Some("Disabled".to_string()),
            }),
            ..Default::default()
        })
        .await
        .unwrap();

    let request = &recorder.sent()[0];
    assert_eq!(request.method, "PUT");
    assert_eq!(
        request.uri,
        format!("https://{PHYSICAL_HOST}/?agenticBucket&status")
    );
    assert_eq!(
        request.body_text(),
        "<AgenticBucketStatus><Status>Disabled</Status></AgenticBucketStatus>"
    );

    // Without the status the request is refused before the transport sees it.
    let err = client
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("the status is required");
    assert!(err.to_string().contains("agentic_bucket_status"), "{err}");
    assert_eq!(recorder.sent().len(), 1);
}

#[tokio::test]
async fn a_missing_required_field_sends_nothing() {
    let recorder = Recorder::new();
    let client = agentic_client(recorder.clone());

    let err = client
        .get_agentic_bucket(&GetAgenticBucketRequest::default())
        .await
        .expect_err("the bucket is required");
    assert!(err.to_string().contains("bucket"), "{err}");

    let err = client
        .put_agentic_bucket_acl(&PutAgenticBucketAclRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("the acl is required");
    assert!(err.to_string().contains("acl"), "{err}");

    let err = client
        .put_agentic_bucket_encryption(&PutAgenticBucketEncryptionRequest::default())
        .await
        .expect_err("the rule is required");
    assert!(err.to_string().contains("bucket"), "{err}");

    assert!(recorder.sent().is_empty());
}

#[tokio::test]
async fn an_error_response_surfaces_as_a_service_error() {
    let recorder = Recorder::with_responses(vec![(
        404,
        "<Error><Code>NoSuchAgenticBucket</Code><Message>gone</Message>\
         <RequestId>id-1</RequestId></Error>"
            .to_string(),
    )]);
    let client = agentic_client(recorder.clone());

    let err = client
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("a 404 is an error");

    let error = err
        .downcast_ref::<ServiceError>()
        .expect("the service answered with its own error");
    assert_eq!(error.status_code(), 404);
    assert_eq!(error.error_code(), "NoSuchAgenticBucket");
    assert_eq!(error.request_id(), "id-1");
}

fn bucket_page(names: &[&str], truncated: bool, token: &str) -> String {
    let summary: String = names
        .iter()
        .map(|name| format!("<AgenticBucket><Name>{name}</Name></AgenticBucket>"))
        .collect();
    format!(
        "<ListAgenticBucketsResult><Region>cn-hangzhou</Region>\
         <IsTruncated>{truncated}</IsTruncated>\
         <NextContinuationToken>{token}</NextContinuationToken>\
         <AgenticBuckets>{summary}</AgenticBuckets></ListAgenticBucketsResult>"
    )
}

#[tokio::test]
async fn list_agentic_buckets_paginator_carries_the_token() {
    let recorder = Recorder::with_responses(vec![
        (200, bucket_page(&["first"], true, "two")),
        (200, bucket_page(&["second"], false, "")),
    ]);
    let client = agentic_client(recorder.clone());
    let mut paginator = client.paginator(ListAgenticBucketsRequest {
        max_keys: Some(1),
        ..Default::default()
    });

    let mut names = Vec::new();
    while paginator.has_next() {
        let page = paginator.next_page().await.unwrap();
        names.extend(
            page.agentic_buckets()
                .iter()
                .map(|bucket| bucket.name.clone().unwrap_or_default()),
        );
    }

    assert_eq!(names, ["first", "second"]);
    assert!(!paginator.has_next());

    // The listing is service level: the region host, no bucket label, the cursor on page two.
    let requests = recorder.sent();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0]
            .uri
            .starts_with("https://oss-cn-hangzhou.aliyuncs.com/?agenticBucket"),
        "{}",
        requests[0].uri
    );
    assert!(requests[0].uri.contains("max-keys=1"));
    assert!(!requests[0].uri.contains("continuation-token"));
    assert!(requests[1].uri.contains("continuation-token=two"));
}

#[tokio::test]
async fn a_paginator_past_the_end_reports_no_more_pages() {
    let recorder = Recorder::with_responses(vec![(200, bucket_page(&["only"], false, ""))]);
    let client = agentic_client(recorder.clone());
    let mut paginator = client.paginator(ListAgenticBucketsRequest::default());

    paginator.next_page().await.unwrap();
    assert!(!paginator.has_next());

    let err = paginator.next_page().await.expect_err("the walk has ended");
    let error = err
        .downcast_ref::<ClientError>()
        .expect("the client reports the end of the listing itself");
    assert_eq!(error.code(), "NoMorePages");
    // The refusal sent nothing: the scripted responses are still unused.
    assert_eq!(recorder.sent().len(), 1);
}

fn space_page(names: &[&str], truncated: bool, token: &str) -> String {
    let summary: String = names
        .iter()
        .map(|name| format!("<BucketSpace><Name>{name}</Name></BucketSpace>"))
        .collect();
    format!(
        "<ListBucketSpacesResult><Prefix>p-</Prefix><MaxKeys>1</MaxKeys>\
         <IsTruncated>{truncated}</IsTruncated>\
         <NextContinuationToken>{token}</NextContinuationToken><BucketSpaces>{summary}</BucketSpaces>\
         </ListBucketSpacesResult>"
    )
}

#[tokio::test]
async fn list_bucket_spaces_paginator_pages_the_spaces() {
    let recorder = Recorder::with_responses(vec![
        (200, space_page(&["p-one"], true, "next")),
        (200, space_page(&["p-two"], false, "")),
    ]);
    let client = agentic_client(recorder.clone());
    let mut paginator = client.paginator(ListBucketSpacesRequest {
        bucket: Some("my-agentic".to_string()),
        prefix: Some("p-".to_string()),
        max_keys: Some(1),
        ..Default::default()
    });

    let pages = paginator.stream().try_collect::<Vec<_>>().await.unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].prefix(), "p-");
    assert_eq!(pages[0].bucket_spaces()[0].name.as_deref(), Some("p-one"));
    assert_eq!(pages[1].bucket_spaces()[0].name.as_deref(), Some("p-two"));
    let requests = recorder.sent();
    assert_eq!(requests.len(), 2);
    assert!(
        requests[0]
            .uri
            .starts_with(&format!("https://{PHYSICAL_HOST}/?agenticBucket")),
        "{}",
        requests[0].uri
    );
    assert!(requests[0].uri.contains("bucketSpace"));
    assert!(requests[1].uri.contains("continuation-token=next"));
}

/// The options a paginator is created with are the options every page is sent with.
#[tokio::test]
async fn paginator_options_reach_every_page() {
    let recorder = Recorder::with_responses(vec![
        (503, String::new()),
        (503, String::new()),
        (503, String::new()),
        (503, String::new()),
    ]);
    let config = Config::new()
        .with_region("cn-hangzhou")
        .with_account_id("1234567890123456")
        .with_credentials_provider(Arc::new(AnonymousCredentialsProvider))
        .with_retry_max_attempts(2)
        .with_http_transport(recorder.clone())
        .with_log_level(LogLevel::Off);
    let client = AgenticBucketClient::new(&config).unwrap();

    // The client budget of two attempts is spent on the first page.
    let mut paginator = client.paginator(ListAgenticBucketsRequest::default());
    assert!(paginator.next_page().await.is_err());
    assert_eq!(recorder.sent().len(), 2);

    // One attempt of the options leaves a single request for the next page.
    let mut paginator = client.paginator_with_options(
        ListAgenticBucketsRequest::default(),
        OperationOptions {
            retry_max_attempts: Some(1),
            ..Default::default()
        },
    );
    assert!(paginator.next_page().await.is_err());
    assert_eq!(recorder.sent().len(), 3);
}
