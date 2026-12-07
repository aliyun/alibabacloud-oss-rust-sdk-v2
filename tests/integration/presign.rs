// Integration tests for presigned URLs, run against a real OSS endpoint for
// both signature versions.
//
// Every presigned URL is sent with a plain HTTP client instead of the SDK, so
// the request behaves like one made by a caller that has no credentials at all.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use alibabacloud_oss_sdk_rust_v2::client::{Client, PresignOptions, PresignResult};
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::AnonymousCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    AbortMultipartUploadRequest, CompleteMultipartUpload, CompleteMultipartUploadRequest,
    DeleteObjectRequest, GetObjectRequest, HeadObjectRequest, InitiateMultipartUploadRequest, Part,
    PutObjectRequest, UploadPartRequest,
};
use alibabacloud_oss_sdk_rust_v2::SignatureVersion;

use crate::common::*;
use crate::env_config_or_skip;

/// A client that signs with `version` and presigns anonymously.
fn anonymous_client(cfg: &EnvConfig, version: SignatureVersion) -> Client {
    Client::new(
        &Config::default()
            .with_endpoint(&cfg.endpoint)
            .with_region(&cfg.region)
            .with_credentials_provider(Arc::new(AnonymousCredentialsProvider::new()))
            .with_signature_version(version),
    )
    .expect("client with anonymous credentials")
}

/// The status and the body text of a raw response.
async fn read(response: reqwest::Response) -> (u16, String) {
    let status = response.status().as_u16();
    (status, response.text().await.unwrap_or_default())
}

/// The value of a response header, empty when the header is absent.
fn header_of(response: &reqwest::Response, name: &str) -> String {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

/// The keys of the query part of a URL.
fn query_keys(url: &str) -> Vec<&str> {
    url.split_once('?')
        .map(|(_, query)| {
            query
                .split('&')
                .filter_map(|pair| pair.split('=').next())
                .collect()
        })
        .unwrap_or_default()
}

/// Asserts that the URL carries the authentication parameters of `version` in
/// its query, and none of the other version's.
fn assert_auth_query(result: &PresignResult, version: SignatureVersion) {
    let keys = query_keys(result.url.as_str());
    let has = |name: &str| keys.contains(&name);
    match version {
        SignatureVersion::V1 => {
            assert!(has("OSSAccessKeyId"), "url: {}", result.url);
            assert!(has("Expires"), "url: {}", result.url);
            assert!(has("Signature"), "url: {}", result.url);
            assert!(!has("x-oss-signature"), "url: {}", result.url);
        }
        SignatureVersion::V4 => {
            assert!(has("x-oss-signature-version"), "url: {}", result.url);
            assert!(has("x-oss-credential"), "url: {}", result.url);
            assert!(has("x-oss-date"), "url: {}", result.url);
            assert!(has("x-oss-expires"), "url: {}", result.url);
            assert!(has("x-oss-signature"), "url: {}", result.url);
            assert!(!has("Signature"), "url: {}", result.url);
        }
    }
}

/// Sends a presigned request with a plain HTTP client, with the body and the
/// signed headers the URL expects.
async fn send_presigned(result: &PresignResult, body: Option<&str>) -> reqwest::Response {
    let method =
        reqwest::Method::from_bytes(result.method.as_str().as_bytes()).expect("presigned method");
    let mut request = reqwest::Client::new().request(method, result.url.as_str());
    if let Some(body) = body {
        request = request.body(body.to_string());
    }
    for (name, value) in result.signed_headers.iter() {
        request = request.header(name, value);
    }
    request.send().await.expect("presigned request failed")
}

/// Sends a presigned request with one of its signed headers left out.
async fn send_presigned_without(result: &PresignResult, name: &str) -> reqwest::Response {
    let method =
        reqwest::Method::from_bytes(result.method.as_str().as_bytes()).expect("presigned method");
    let mut request = reqwest::Client::new().request(method, result.url.as_str());
    for (header, value) in result.signed_headers.iter() {
        if header != name {
            request = request.header(header, value);
        }
    }
    request.send().await.expect("presigned request failed")
}

/// The `<UploadId>` text of an InitiateMultipartUpload response body.
fn upload_id_of(body: &str) -> String {
    let open = "<UploadId>";
    let close = "</UploadId>";
    let start = body.find(open).expect("UploadId element") + open.len();
    let end = start + body[start..].find(close).expect("closing UploadId");
    body[start..end].to_string()
}

async fn remove_object(client: &Client, bucket: &str, key: &str) {
    let result = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(result.status(), 204);
}

/// Presigned GetObject and HeadObject URLs download the object, and a request
/// that changes the method or the credentials is refused.
async fn check_presign_get(cfg: &EnvConfig, version: SignatureVersion) {
    let client = make_client_with_version(cfg, &cfg.access_key_id, &cfg.access_key_secret, version);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    // The key carries characters that have to be escaped in the URL path.
    let key = unique_key("presign get+=/x");
    let content = "hello presigned url";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    let expiration = SystemTime::now() + Duration::from_secs(3600);
    let request = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    let result = client
        .presign(
            &request,
            PresignOptions::default().with_expiration(expiration),
        )
        .await
        .expect("presign get_object failed");
    assert_eq!(result.method, http::Method::GET);
    assert_eq!(result.expiration, Some(expiration));
    assert!(result.signed_headers.is_empty());
    assert_auth_query(&result, version);
    assert!(
        result.url.contains("presign%20get%2B%3D/x"),
        "url: {}",
        result.url
    );

    let response = send_presigned(&result, None).await;
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert_eq!(body, content);

    // A presigned URL only works with the method it was signed for. A HEAD
    // response carries no body, so the mismatch is shown through DELETE.
    let response = reqwest::Client::new()
        .delete(result.url.as_str())
        .send()
        .await
        .expect("delete with a presigned get url failed");
    let (status, body) = read(response).await;
    assert_eq!(status, 403, "body: {body}");
    assert!(body.contains("SignatureDoesNotMatch"), "body: {body}");

    // HeadObject presigns a HEAD URL whose metadata matches the object.
    let head = client
        .presign(
            &HeadObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign head_object failed");
    assert_eq!(head.method, http::Method::HEAD);
    assert_auth_query(&head, version);
    let response = send_presigned(&head, None).await;
    let content_length = header_of(&response, "content-length");
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert_eq!(content_length, content.len().to_string());

    // Response overrides are signed parameters of the URL.
    let overridden = client
        .presign(
            &GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                response_content_disposition: Some(
                    "attachment; filename=\"presign.txt\"".to_string(),
                ),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign get_object with an override failed");
    assert_auth_query(&overridden, version);
    let response = send_presigned(&overridden, None).await;
    let disposition = header_of(&response, "content-disposition");
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert!(
        disposition.contains("presign.txt"),
        "content-disposition: {disposition}"
    );
    assert_eq!(body, content);

    match version {
        // A V4 URL cannot be signed with an expiration that is already past.
        SignatureVersion::V4 => {
            let err = client
                .presign(
                    &request,
                    PresignOptions::default()
                        .with_expiration(SystemTime::now() - Duration::from_secs(60)),
                )
                .await
                .expect_err("a past expiration is rejected");
            assert!(
                err.to_string()
                    .contains("expiration is before the current time"),
                "{err}"
            );
        }
        // A V1 URL carries the moment itself, and the service refuses it.
        SignatureVersion::V1 => {
            let expired = client
                .presign(
                    &request,
                    PresignOptions::default()
                        .with_expiration(SystemTime::now() - Duration::from_secs(60)),
                )
                .await
                .expect("presign with a past expiration failed");
            let response = send_presigned(&expired, None).await;
            let (status, body) = read(response).await;
            assert_eq!(status, 403, "body: {body}");
            assert!(body.contains("expired"), "body: {body}");
        }
    }

    // An anonymous client presigns a URL that carries no signature at all.
    let unsigned = anonymous_client(cfg, version)
        .presign(&request, PresignOptions::default())
        .await
        .expect("presign anonymously failed");
    assert_eq!(unsigned.expiration, None);
    assert!(unsigned.signed_headers.is_empty());
    assert!(query_keys(unsigned.url.as_str()).is_empty());
    let response = send_presigned(&unsigned, None).await;
    let (status, body) = read(response).await;
    assert_eq!(status, 403, "body: {body}");
    assert!(body.contains("AccessDenied"), "body: {body}");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

/// A presigned PutObject URL uploads an object with the signed content type and
/// user metadata, and refuses a request that drops a signed header.
async fn check_presign_put(cfg: &EnvConfig, version: SignatureVersion) {
    let client = make_client_with_version(cfg, &cfg.access_key_id, &cfg.access_key_secret, version);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("presign put");
    let content = "hello presigned put";
    let expiration = SystemTime::now() + Duration::from_secs(3600);

    create_bucket(&client, &bucket).await;

    let request = PutObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        content_type: Some("text/plain".to_string()),
        metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
        ..Default::default()
    };
    let result = client
        .presign(
            &request,
            PresignOptions::default().with_expiration(expiration),
        )
        .await
        .expect("presign put_object failed");
    assert_eq!(result.method, http::Method::PUT);
    assert_eq!(result.expiration, Some(expiration));
    assert_eq!(
        result.signed_headers.get("content-type"),
        Some("text/plain")
    );
    assert_eq!(
        result.signed_headers.get("x-oss-meta-author"),
        Some("alice")
    );
    assert_auth_query(&result, version);

    let response = send_presigned(&result, Some(content)).await;
    let etag = header_of(&response, "etag");
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert!(!etag.is_empty());

    // The object is readable through the SDK, with the signed headers stored.
    assert_eq!(get_data(&client, &bucket, &key).await, content.as_bytes());
    let head = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.headers().get("content-type"), Some("text/plain"));
    assert_eq!(head.headers().get("x-oss-meta-author"), Some("alice"));

    // The same URL without one of the signed headers no longer matches.
    let other_key = unique_key("presign put dropped header");
    let dropped = client
        .presign(
            &PutObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(other_key.clone()),
                content_type: Some("text/plain".to_string()),
                metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign put_object failed");
    let response = send_presigned_without(&dropped, "x-oss-meta-author").await;
    let (status, body) = read(response).await;
    assert_eq!(status, 403, "body: {body}");
    assert!(body.contains("SignatureDoesNotMatch"), "body: {body}");

    remove_object(&client, &bucket, &key).await;
    remove_object(&client, &bucket, &other_key).await;
    delete_bucket(&client, &bucket).await;
}

/// Presigned URLs drive a whole multipart upload: initiate, upload a part,
/// complete, and abort an upload that is never completed.
async fn check_presign_multipart(cfg: &EnvConfig, version: SignatureVersion) {
    let client = make_client_with_version(cfg, &cfg.access_key_id, &cfg.access_key_secret, version);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("presign multipart");
    let part = "hello presigned part";

    create_bucket(&client, &bucket).await;

    let initiate = client
        .presign(
            &InitiateMultipartUploadRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign initiate_multipart_upload failed");
    assert_eq!(initiate.method, http::Method::POST);
    assert_auth_query(&initiate, version);

    let response = send_presigned(&initiate, None).await;
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    let upload_id = upload_id_of(&body);
    assert!(!upload_id.is_empty());

    // The uploadId and partNumber of the URL are part of the signature.
    let upload = client
        .presign(
            &UploadPartRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                part_number: Some(1),
                upload_id: Some(upload_id.clone()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign upload_part failed");
    assert_eq!(upload.method, http::Method::PUT);
    let response = send_presigned(&upload, Some(part)).await;
    let etag = header_of(&response, "etag");
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert!(!etag.is_empty());

    // The complete request carries a content-md5 that covers its XML body.
    let complete_request = CompleteMultipartUploadRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        upload_id: Some(upload_id.clone()),
        complete_multipart_upload: Some(CompleteMultipartUpload {
            parts: vec![Part {
                part_number: Some(1),
                etag: Some(etag),
                ..Default::default()
            }],
        }),
        ..Default::default()
    };
    let complete = client
        .presign(&complete_request, PresignOptions::default())
        .await
        .expect("presign complete_multipart_upload failed");
    assert_eq!(complete.method, http::Method::POST);
    assert!(complete
        .signed_headers
        .get("content-md5")
        .is_some_and(|value| !value.is_empty()));

    // The XML body the SDK serializes is the one the content-md5 covers.
    let body = quick_xml::se::to_string_with_root(
        "CompleteMultipartUpload",
        &complete_request
            .complete_multipart_upload
            .expect("complete request body"),
    )
    .expect("serialize the complete request body");
    let response = send_presigned(&complete, Some(body.as_str())).await;
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert_eq!(get_data(&client, &bucket, &key).await, part.as_bytes());

    // An upload started through a presigned URL is aborted by one as well.
    let other_key = unique_key("presign multipart abort");
    let second = client
        .presign(
            &InitiateMultipartUploadRequest {
                bucket: Some(bucket.clone()),
                key: Some(other_key.clone()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign the second initiate failed");
    let response = send_presigned(&second, None).await;
    let (status, body) = read(response).await;
    assert_eq!(status, 200, "body: {body}");
    let second_upload_id = upload_id_of(&body);

    let abort = client
        .presign(
            &AbortMultipartUploadRequest {
                bucket: Some(bucket.clone()),
                key: Some(other_key.clone()),
                upload_id: Some(second_upload_id),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign abort_multipart_upload failed");
    assert_eq!(abort.method, http::Method::DELETE);
    let response = send_presigned(&abort, None).await;
    let (status, body) = read(response).await;
    assert_eq!(status, 204, "body: {body}");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

/// Presigning runs without a request: the expiration bounds and the required
/// fields of the request are checked against the client configuration.
#[tokio::test]
#[serial_test::serial]
async fn test_presign_expiration_bounds() {
    let cfg = env_config_or_skip!();
    let request = GetObjectRequest {
        bucket: Some("bucket".to_string()),
        key: Some("key".to_string()),
        ..Default::default()
    };

    let v4 = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V4,
    );

    // A V4 URL is valid for at most 7 days.
    let err = v4
        .presign(
            &request,
            PresignOptions::default()
                .with_expiration(SystemTime::now() + Duration::from_secs(7 * 24 * 3600 + 60)),
        )
        .await
        .expect_err("an expiration beyond 7 days is rejected");
    assert!(err.to_string().contains("7 days"), "{err}");

    // A V1 URL has no upper bound and carries the expiration moment itself.
    let v1 = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let expiration = SystemTime::now() + Duration::from_secs(30 * 24 * 3600);
    let result = v1
        .presign(
            &request,
            PresignOptions::default().with_expiration(expiration),
        )
        .await
        .expect("presign with a V1 client failed");
    let epoch = expiration
        .duration_since(UNIX_EPOCH)
        .expect("the expiration is after the epoch")
        .as_secs();
    assert!(
        result.url.contains(&format!("Expires={}", epoch)),
        "url: {}",
        result.url
    );

    // Without an expiration the URL is valid for 15 minutes.
    let before = SystemTime::now();
    let result = v4
        .presign(&request, PresignOptions::default())
        .await
        .expect("presign with the default expiration failed");
    let expected = before + Duration::from_secs(15 * 60);
    let expiration = result.expiration.expect("a default expiration");
    let drift = expiration
        .duration_since(expected)
        .or_else(|_| expected.duration_since(expiration))
        .expect("the drift of the default expiration");
    assert!(drift < Duration::from_secs(10), "drift: {drift:?}");

    // A request missing a required field fails before the signing.
    let err = v4
        .presign(&GetObjectRequest::default(), PresignOptions::default())
        .await
        .expect_err("a request without a bucket is rejected");
    assert!(err.to_string().contains("bucket"), "{err}");
}

#[tokio::test]
#[serial_test::serial]
async fn test_presign_get_object_v4() {
    let cfg = env_config_or_skip!();
    check_presign_get(&cfg, SignatureVersion::V4).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_presign_get_object_v1() {
    let cfg = env_config_or_skip!();
    check_presign_get(&cfg, SignatureVersion::V1).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_presign_put_object_v4() {
    let cfg = env_config_or_skip!();
    check_presign_put(&cfg, SignatureVersion::V4).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_presign_put_object_v1() {
    let cfg = env_config_or_skip!();
    check_presign_put(&cfg, SignatureVersion::V1).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_presign_multipart_v4() {
    let cfg = env_config_or_skip!();
    check_presign_multipart(&cfg, SignatureVersion::V4).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_presign_multipart_v1() {
    let cfg = env_config_or_skip!();
    check_presign_multipart(&cfg, SignatureVersion::V1).await;
}
