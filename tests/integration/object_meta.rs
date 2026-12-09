// Integration tests for GetObjectMeta.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{DeleteObjectRequest, GetObjectMetaRequest};

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_meta() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("meta");
    let content = "metadata test content";

    create_bucket(&client, &bucket).await;
    let put = put_text(&client, &bucket, &key, content).await;

    let result = client
        .get_object_meta(&GetObjectMetaRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_meta failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.content_length(), content.len() as i64);
    assert_eq!(result.etag(), put.etag());
    assert!(!result.last_modified().is_empty());
    assert!(result.last_modified_time().is_some());

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_meta_nonexistent() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .get_object_meta(&GetObjectMetaRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("get_object_meta for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);

    delete_bucket(&client, &bucket).await;
}
