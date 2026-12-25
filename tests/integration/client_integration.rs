// Integration tests for the client executor stack against a real OSS endpoint.
//
// Configuration comes from the OSS_TEST_* environment variables (see
// common/mod.rs). When the variables are absent the tests skip.

use std::sync::Arc;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;
use alibabacloud_oss_v2::models::{
    DeleteObjectRequest, GetObjectRequest, HeadObjectRequest, PutObjectRequest,
};
use alibabacloud_oss_v2::{
    OperationInput, OperationOptions, RequestBody, ServiceError, SignatureVersion,
};

// Scenario: normal case. Upload, head, get, list and delete an object,
// verifying the actual response content at each step.
#[tokio::test]
#[serial_test::serial]
async fn test_object_lifecycle_normal() {
    let cfg = env_config_or_skip!();
    let config = Config::default()
        .with_endpoint(&cfg.endpoint)
        .with_region(&cfg.region)
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
            &cfg.access_key_id,
            &cfg.access_key_secret,
            &[],
        )));
    let client = Client::from_config(&config);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("lifecycle");
    let content = "hello executor stack integration test";

    create_bucket(&client, &bucket).await;

    // PutObject: verify status and ETag.
    let put_result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string(content.to_string())),
            content_type: Some("text/plain".to_string()),
            object_acl: Some("default".to_string()),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(put_result.status(), 200);
    let put_etag = put_result.etag().to_string();
    assert!(!put_etag.is_empty());
    assert!(
        put_result
            .headers()
            .get("x-oss-request-id")
            .is_some_and(|v| !v.is_empty())
    );

    // HeadObject: verify length and ETag agree with the upload.
    let head_result = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head_result.status(), 200);
    assert_eq!(head_result.content_length(), content.len() as i64);
    assert_eq!(head_result.etag(), put_etag);

    // GetObject: verify the downloaded bytes and content type.
    let mut get_result = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object failed");
    assert_eq!(get_result.status(), 200);
    assert_eq!(get_result.content_type(), "text/plain");
    let data = read_body(&mut get_result).await;
    assert_eq!(data, content.as_bytes());

    // ListObjectsV2: verify the object appears with the right key and size.
    let list_result = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            prefix: Some("test-oss-object/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 failed");
    assert_eq!(list_result.status(), 200);
    assert_eq!(list_result.name(), bucket);
    let listed = list_result
        .contents()
        .iter()
        .find(|o| o.key.as_deref() == Some(key.as_str()))
        .expect("uploaded object not found in list result");
    assert_eq!(listed.size, Some(content.len() as i64));

    // DeleteObject, then confirm the object is gone.
    let delete_result = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(delete_result.status(), 204);

    let err = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_object after delete should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}

// Scenario: invalid input. Validation must fail on the client side before
// any request is sent.
#[tokio::test]
#[serial_test::serial]
async fn test_invalid_input() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);

    // Invalid bucket name is rejected by input validation.
    let input = OperationInput {
        op_name: "PutObject".to_string(),
        method: http::Method::PUT,
        bucket: Some("Invalid_Bucket".to_string()),
        key: Some("object.txt".to_string()),
        ..Default::default()
    };
    let err = client
        .invoke_operation(&input, OperationOptions::default())
        .await
        .expect_err("invalid bucket name should fail");
    assert!(
        err.to_string().contains("input.bucket is invalid"),
        "unexpected error: {}",
        err
    );
    assert!(err.downcast_ref::<ServiceError>().is_none());

    // Empty key is rejected by input validation.
    let input = OperationInput {
        op_name: "GetObject".to_string(),
        method: http::Method::GET,
        bucket: Some(unique_bucket_name(&cfg.bucket_prefix)),
        key: Some(String::new()),
        ..Default::default()
    };
    let err = client
        .invoke_operation(&input, OperationOptions::default())
        .await
        .expect_err("empty key should fail");
    assert!(
        err.to_string().contains("input.key is invalid"),
        "unexpected error: {}",
        err
    );
    assert!(err.downcast_ref::<ServiceError>().is_none());
}

// Scenario: resource does not exist. Verify the parsed service error
// (status code, error code, request id) for a missing object.
#[tokio::test]
#[serial_test::serial]
async fn test_resource_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-object-at-all.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("get_object for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");
    assert!(!e.error_message().is_empty());
    assert!(!e.request_id().is_empty());

    // HEAD has no response body; the status code must still surface.
    let err = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-object-at-all.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("head_object for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);

    delete_bucket(&client, &bucket).await;
}

// Scenario: invalid credentials. Verify the service rejects the request
// with 403 / InvalidAccessKeyId. The bucket must exist, otherwise OSS
// answers 404 NoSuchBucket before checking the credentials.
#[tokio::test]
#[serial_test::serial]
async fn test_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("request with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");
    assert!(!e.request_id().is_empty());

    delete_bucket(&good_client, &bucket).await;
}

// Scenario: signature version 1. The V1 canonicalized resource is built from
// the query parameters the request carries, so an object whose key needs
// escaping, a response override and a pagination token cover the whole signing
// path against the service.
#[tokio::test]
#[serial_test::serial]
async fn test_signature_version_v1() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("v1 sign+=/x");
    let content = "hello v1 signature";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, content).await;
    assert_eq!(get_data(&client, &bucket, &key).await, content.as_bytes());

    // A response override is signed and reaches the response headers.
    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            response_content_disposition: Some("attachment; filename=\"v1.txt\"".to_string()),
            ..Default::default()
        })
        .await
        .expect("get_object with a response override failed");
    assert_eq!(read_body(&mut result).await, content.as_bytes());
    assert!(
        result
            .headers()
            .get("content-disposition")
            .is_some_and(|value| value.contains("v1.txt"))
    );

    // A continuation token is a signed parameter carrying an escaped value.
    let other_key = unique_key("v1 other");
    put_text(&client, &bucket, &other_key, "second object").await;
    let prefix = "test-oss-object/".to_string();
    let first = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            prefix: Some(prefix.clone()),
            max_keys: Some(1),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 failed");
    assert_eq!(first.contents().len(), 1);
    assert!(first.is_truncated());
    let token = first.next_continuation_token().to_string();
    assert!(!token.is_empty());

    let second = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            prefix: Some(prefix),
            continuation_token: Some(token.clone()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 with a continuation token failed");
    assert_eq!(second.continuation_token(), token);
    assert_eq!(second.contents().len(), 1);

    for key in [key, other_key] {
        let delete_result = client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
        assert_eq!(delete_result.status(), 204);
    }

    delete_bucket(&client, &bucket).await;
}
