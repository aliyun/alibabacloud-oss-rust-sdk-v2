// Integration tests for service-level operations: ListBuckets.

mod common;

use common::*;

use alibabacloud_oss_sdk_rust_v2::models::ListBucketsRequest;

#[tokio::test]
#[serial_test::serial]
async fn test_list_buckets_with_prefix() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let result = client
        .list_buckets(&ListBucketsRequest {
            prefix: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_buckets failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert!(result.owner.is_some());
    let found = result
        .buckets
        .iter()
        .find(|b| b.name.as_deref() == Some(bucket.as_str()))
        .expect("created bucket not listed");
    assert!(found
        .location
        .as_deref()
        .map_or(false, |l| l.contains(&cfg.region)));

    delete_bucket(&client, &bucket).await;

    // After deletion the bucket must no longer be listed.
    let result = client
        .list_buckets(&ListBucketsRequest {
            prefix: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_buckets after delete failed");
    assert!(!result
        .buckets
        .iter()
        .any(|b| b.name.as_deref() == Some(bucket.as_str())));
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_buckets_max_keys() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);

    let result = client
        .list_buckets(&ListBucketsRequest {
            max_keys: Some(1),
            ..Default::default()
        })
        .await
        .expect("list_buckets failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert!(result.buckets.len() <= 1);
}
