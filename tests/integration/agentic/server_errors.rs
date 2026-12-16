//! Error propagation with credentials the service does not accept. Create and List are
//! rejected with `403 InvalidAccessKeyId`, and Get answers `404 NoSuchAgenticBucket`. The
//! ec values are checked for presence.

use crate::agentic_env_or_skip;
use crate::common::service_error;

use alibabacloud_oss_sdk_rust_v2::agentic::{
    CreateAgenticBucketRequest, GetAgenticBucketRequest, ListAgenticBucketsRequest,
};

#[tokio::test]
#[serial_test::serial]
async fn test_invalid_credentials() {
    let env = agentic_env_or_skip!();
    let client = env.client_with_invalid_credentials();
    let bucket = env.bucket_name();

    let err = client
        .create_agentic_bucket(&CreateAgenticBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("a write with invalid credentials should be refused");
    let error = service_error(err.as_ref());
    assert_eq!(error.status_code(), 403);
    assert_eq!(error.error_code(), "InvalidAccessKeyId");
    assert!(!error.ec().is_empty());
    assert!(!error.request_id().is_empty());

    let err = client
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("a read with invalid credentials should be refused");
    let error = service_error(err.as_ref());
    assert_eq!(error.status_code(), 404);
    assert_eq!(error.error_code(), "NoSuchAgenticBucket");
    assert!(!error.ec().is_empty());
    assert!(!error.request_id().is_empty());

    let err = client
        .list_agentic_buckets(&ListAgenticBucketsRequest::default())
        .await
        .expect_err("a listing with invalid credentials should be refused");
    let error = service_error(err.as_ref());
    assert_eq!(error.status_code(), 403);
    assert_eq!(error.error_code(), "InvalidAccessKeyId");
    assert!(!error.ec().is_empty());
    assert!(!error.request_id().is_empty());
}
