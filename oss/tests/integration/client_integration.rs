// Integration tests for the client executor stack against a real OSS endpoint.
//
// Configuration comes from the OSS_TEST_* environment variables (see
// common/mod.rs). When the variables are absent the tests skip.

mod common;

use common::*;

use alibabacloud_oss_sdk_rust_v2::client::BodyDataReader;
use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteObjectRequest, GetObjectRequest, HeadObjectRequest, PutObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::{BodyContent, OperationInput, OperationOptions, ServiceError};

// Scenario: normal case. Upload, head, get, list and delete an object,
// verifying the actual response content at each step.
#[tokio::test]
#[serial_test::serial]
async fn test_object_lifecycle_normal() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("lifecycle");
    let content = "hello executor stack integration test";

    create_bucket(&client, &bucket).await;

    // PutObject: verify status and ETag.
    let put_result = client
        .put_object(PutObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            body: Some(BodyContent::from_text(content.to_string(), None)),
            content_type: Some("text/plain".to_string()),
            object_acl: "default".to_string(),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(put_result.common.status, http::StatusCode::OK);
    let put_etag = put_result.etag.expect("ETag missing in PutObject result");
    assert!(!put_etag.is_empty());
    assert!(put_result
        .common
        .headers
        .get("x-oss-request-id")
        .map_or(false, |v| !v.is_empty()));

    // HeadObject: verify length and ETag agree with the upload.
    let head_result = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head_result.common.status, http::StatusCode::OK);
    assert_eq!(head_result.content_length, Some(content.len() as u64));
    assert_eq!(head_result.etag.as_deref(), Some(put_etag.as_str()));

    // GetObject: verify the downloaded bytes and content type.
    let mut get_result = client
        .get_object(&GetObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("get_object failed");
    assert_eq!(get_result.common.status, http::StatusCode::OK);
    assert_eq!(get_result.content_type.as_deref(), Some("text/plain"));
    let data = get_result.get_all_data().await.expect("read body failed");
    assert_eq!(data, content.as_bytes());

    // ListObjectsV2: verify the object appears with the right key and size.
    let list_result = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: bucket.clone(),
            prefix: Some("test-oss-object/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 failed");
    assert_eq!(list_result.common.status, http::StatusCode::OK);
    assert_eq!(list_result.name.as_deref(), Some(bucket.as_str()));
    let listed = list_result
        .contents
        .iter()
        .find(|o| o.key.as_deref() == Some(key.as_str()))
        .expect("uploaded object not found in list result");
    assert_eq!(listed.size, content.len() as i64);

    // DeleteObject, then confirm the object is gone.
    let delete_result = client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(delete_result.common.status, http::StatusCode::NO_CONTENT);

    let err = client
        .get_object(&GetObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect_err("get_object after delete should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchKey");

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
            bucket: bucket.clone(),
            key: "no-such-object-at-all.txt".to_string(),
            ..Default::default()
        })
        .await
        .expect_err("get_object for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchKey");
    assert!(!e.message.is_empty());
    assert!(!e.request_id.is_empty());

    // HEAD has no response body; the status code must still surface.
    let err = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: "no-such-object-at-all.txt".to_string(),
            ..Default::default()
        })
        .await
        .expect_err("head_object for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);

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
            bucket: bucket.clone(),
            ..Default::default()
        })
        .await
        .expect_err("request with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::FORBIDDEN);
    assert_eq!(e.code, "InvalidAccessKeyId");
    assert!(!e.request_id.is_empty());

    delete_bucket(&good_client, &bucket).await;
}
