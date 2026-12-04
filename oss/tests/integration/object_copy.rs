// Integration tests for CopyObject: basic copy, metadata directive,
// storage class, forbid-overwrite and missing source.

mod common;

use common::*;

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
            bucket: bucket.clone(),
            key: dest.clone(),
            copy_source: format!("/{}/{}", bucket, source),
            ..Default::default()
        })
        .await
        .expect("copy_object failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert!(result.etag.is_some());
    assert!(result.last_modified.is_some());

    // The destination must hold the same bytes.
    assert_eq!(get_data(&client, &bucket, &dest).await, content.as_bytes());

    for key in [&source, &dest] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: bucket.clone(),
                key: key.to_string(),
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

    let mut request = alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest {
        bucket: bucket.clone(),
        key: source.clone(),
        body: Some(alibabacloud_oss_sdk_rust_v2::BodyContent::from_text(
            "meta copy".to_string(),
            None,
        )),
        content_type: Some("text/plain".to_string()),
        ..Default::default()
    };
    request
        .common
        .headers
        .insert("x-oss-meta-origin".to_string(), "source".to_string());
    client.put_object(request).await.expect("put_object failed");

    // REPLACE directive with new metadata.
    let mut copy = CopyObjectRequest {
        bucket: bucket.clone(),
        key: dest.clone(),
        copy_source: format!("/{}/{}", bucket, source),
        metadata_directive: Some("REPLACE".to_string()),
        ..Default::default()
    };
    copy.common.headers.insert(
        "Content-Type".to_string(),
        "application/octet-stream".to_string(),
    );
    copy.common
        .headers
        .insert("x-oss-meta-origin".to_string(), "replaced".to_string());
    let result = client.copy_object(&copy).await.expect("copy_object failed");
    assert_eq!(result.common.status, http::StatusCode::OK);

    let head = client
        .head_object(&alibabacloud_oss_sdk_rust_v2::models::HeadObjectRequest {
            bucket: bucket.clone(),
            key: dest.clone(),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(
        head.common
            .headers
            .get("x-oss-meta-origin")
            .map(|s| s.as_str()),
        Some("replaced")
    );
    assert_eq!(
        head.content_type.as_deref(),
        Some("application/octet-stream")
    );

    for key in [&source, &dest] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: bucket.clone(),
                key: key.to_string(),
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
            bucket: bucket.clone(),
            key: dest.clone(),
            copy_source: format!("/{}/{}", bucket, source),
            forbid_overwrite: Some("true".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("forbid-overwrite copy should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::CONFLICT);
    assert_eq!(e.code, "FileAlreadyExists");

    // The destination must be untouched.
    assert_eq!(
        get_data(&client, &bucket, &dest).await,
        b"existing destination"
    );

    for key in [&source, &dest] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: bucket.clone(),
                key: key.to_string(),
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
            bucket: bucket.clone(),
            key: unique_key("copy-missing-dst"),
            copy_source: format!("/{}/no-such-source.txt", bucket),
            ..Default::default()
        })
        .await
        .expect_err("copy from missing source should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}
