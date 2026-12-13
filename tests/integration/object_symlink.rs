// Integration tests for object symlink operations: PutSymlink, GetSymlink.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteObjectRequest, GetObjectRequest, GetSymlinkRequest, PutSymlinkRequest,
};
use std::collections::HashMap;

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_symlink() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let target = unique_key("symlink-target");
    let link = unique_key("symlink");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &target, "symlink target").await;

    let put = client
        .put_symlink(&PutSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            symlink_target: Some(target.clone()),
            storage_class: Some("IA".to_string()),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            ..Default::default()
        })
        .await
        .expect("put_symlink failed");
    assert_eq!(put.status(), 200);

    let get = client
        .get_symlink(&GetSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            ..Default::default()
        })
        .await
        .expect("get_symlink failed");
    assert_eq!(get.status(), 200);
    // The service returns the target percent-encoded, and the accessor hands the
    // header back verbatim, so the escaped form is what the caller sees.
    assert_eq!(get.symlink_target(), target.replace('/', "%2F"));
    assert!(!get.etag().is_empty());

    // The link resolves to the target when it is read as an object.
    assert_eq!(
        get_data(&client, &bucket, &link).await,
        b"symlink target".to_vec()
    );

    for k in [&link, &target] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(k.to_string()),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

/// Reading a link that was never created is reported as a missing key.
#[tokio::test]
#[serial_test::serial]
async fn test_get_symlink_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .get_symlink(&GetSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-symlink.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("get_symlink for a missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}

/// The service does not check the destination when the link is created, so an
/// unresolved target only shows up once the link is read.
#[tokio::test]
#[serial_test::serial]
async fn test_put_symlink_target_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let link = unique_key("dangling");

    create_bucket(&client, &bucket).await;

    client
        .put_symlink(&PutSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            symlink_target: Some("no-such-target.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect("put_symlink failed");

    let get = client
        .get_symlink(&GetSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            ..Default::default()
        })
        .await
        .expect("get_symlink failed");
    assert_eq!(get.symlink_target(), "no-such-target.txt");

    // Reading through the link is where the missing target shows up.
    let err = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            ..Default::default()
        })
        .await
        .expect_err("reading a link with a missing target should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "SymlinkTargetNotExist");

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(link),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

/// Overwriting is refused when the link is created with forbid-overwrite set and
/// a link of that name already exists.
#[tokio::test]
#[serial_test::serial]
async fn test_put_symlink_forbid_overwrite() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let target = unique_key("forbid-target");
    let link = unique_key("forbid");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &target, "forbid target").await;

    client
        .put_symlink(&PutSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            symlink_target: Some(target.clone()),
            ..Default::default()
        })
        .await
        .expect("put_symlink failed");

    let err = client
        .put_symlink(&PutSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some(link.clone()),
            symlink_target: Some(target.clone()),
            forbid_overwrite: Some("true".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("put_symlink with forbid-overwrite should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 409);
    assert_eq!(e.error_code(), "FileAlreadyExists");

    for k in [&link, &target] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(k.to_string()),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_symlink_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .put_symlink(&PutSymlinkRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-symlink.txt".to_string()),
            symlink_target: Some("no-such-target.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("put_symlink with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}
