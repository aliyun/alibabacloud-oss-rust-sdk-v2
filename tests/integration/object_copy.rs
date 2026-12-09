// Integration tests for CopyObject: basic copy, metadata directive,
// storage class, forbid-overwrite and missing source.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{CopyObjectRequest, DeleteObjectRequest};

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_basic() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("copy-src");
    let dest = unique_key("copy-dst");
    let content = "copy object content";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &source, content).await;

    let result = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            source_bucket: Some(bucket.clone()),
            source_key: Some(source.clone()),
            ..Default::default()
        })
        .await
        .expect("copy_object failed");
    assert_eq!(result.status(), 200);
    assert!(!result.etag().is_empty());
    assert!(
        result.last_modified_time().is_some(),
        "LastModified: {:?}",
        result.headers().get("LastModified")
    );

    // The destination must hold the same bytes.
    assert_eq!(get_data(&client, &bucket, &dest).await, content.as_bytes());

    for key in [&source, &dest] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.to_string()),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_metadata_directive_replace() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("copy-meta-src");
    let dest = unique_key("copy-meta-dst");

    create_bucket(&client, &bucket).await;

    let mut request: alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest =
        alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            body: Some(alibabacloud_oss_sdk_rust_v2::RequestBody::from_string(
                "meta copy".to_string(),
            )),
            content_type: Some("text/plain".to_string()),
            ..Default::default()
        };
    request.set_header("x-oss-meta-origin", "source");
    client
        .put_object(&request)
        .await
        .expect("put_object failed");

    // REPLACE directive with new metadata.
    let mut copy = CopyObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(dest.clone()),
        source_bucket: Some(bucket.clone()),
        source_key: Some(source.clone()),
        metadata_directive: Some("REPLACE".to_string()),
        ..Default::default()
    };
    copy.set_header("Content-Type", "application/octet-stream");
    copy.set_header("x-oss-meta-origin", "replaced");
    let result = client.copy_object(&copy).await.expect("copy_object failed");
    assert_eq!(result.status(), 200);

    let head = client
        .head_object(&alibabacloud_oss_sdk_rust_v2::models::HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.headers().get("x-oss-meta-origin"), Some("replaced"));
    assert_eq!(head.content_type(), "application/octet-stream");

    for key in [&source, &dest] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.to_string()),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_forbid_overwrite() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("copy-fo-src");
    let dest = unique_key("copy-fo-dst");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &source, "source").await;
    put_text(&client, &bucket, &dest, "existing destination").await;

    let err = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            source_bucket: Some(bucket.clone()),
            source_key: Some(source.clone()),
            forbid_overwrite: Some("true".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("forbid-overwrite copy should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 409);
    assert_eq!(e.error_code(), "FileAlreadyExists");

    // The destination must be untouched.
    assert_eq!(
        get_data(&client, &bucket, &dest).await,
        b"existing destination"
    );

    for key in [&source, &dest] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.to_string()),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_nonexistent_source() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(unique_key("copy-missing-dst")),
            source_bucket: Some(bucket.clone()),
            source_key: Some("no-such-source.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("copy from missing source should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}
