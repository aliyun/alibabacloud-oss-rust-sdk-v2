// Integration tests for basic bucket operations:
// PutBucket, GetBucketInfo, DeleteBucket, ListBuckets verification.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::ListBucketsRequest;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketRequest, GetBucketInfoRequest, PutBucketRequest,
};

#[tokio::test]
#[serial_test::serial]
async fn test_create_and_delete_bucket() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    // Create: expect 200.
    create_bucket(&client, &bucket).await;

    // The new bucket must appear in ListBuckets.
    let list = client
        .list_buckets(&ListBucketsRequest {
            prefix: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_buckets failed");
    assert!(
        list.buckets()
            .iter()
            .any(|b| b.name.as_deref() == Some(bucket.as_str()))
    );

    // Delete: expect 204.
    delete_bucket(&client, &bucket).await;

    // After deletion GetBucketInfo must fail with 404 NoSuchBucket.
    let err = client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_info after delete should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_bucket_info() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let result = client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_info failed");
    assert_eq!(result.status(), 200);
    let info = result.bucket_info.as_ref().expect("bucket info missing");
    assert_eq!(info.name.as_deref(), Some(bucket.as_str()));
    assert!(
        info.location
            .as_deref()
            .is_some_and(|l| l.contains(&cfg.region))
    );
    assert_eq!(info.storage_class.as_deref(), Some("Standard"));
    assert!(info.creation_date.is_some());

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_delete_nonexistent_bucket() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("delete of nonexistent bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert!(!e.request_id().is_empty());
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_invalid_name() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);

    // Uppercase/underscore are invalid in bucket names. The SDK validates
    // the name client-side and rejects the request before sending it.
    let err = client
        .put_bucket(&PutBucketRequest {
            bucket: Some("Invalid_Bucket_Name".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("invalid bucket name should fail");
    assert!(
        err.to_string().contains("input.bucket is invalid"),
        "unexpected error: {err}"
    );
}
