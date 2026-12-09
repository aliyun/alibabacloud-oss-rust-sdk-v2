// Integration tests for object ACL operations: PutObjectAcl, GetObjectAcl.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteObjectRequest, GetObjectAclRequest, PutObjectAclRequest,
};

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_object_acl() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("acl");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "acl test").await;

    // Default object ACL follows the bucket (private).
    let result = client
        .get_object_acl(&GetObjectAclRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_acl failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.acl(), "default");
    assert!(
        result
            .access_control_policy
            .as_ref()
            .expect("access_control_policy missing")
            .owner
            .is_some()
    );

    // Set public-read. Some test accounts forbid public object ACLs; in that
    // case the service must answer 403 AccessDenied.
    match client
        .put_object_acl(&PutObjectAclRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            object_acl: Some("public-read".to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(put) => {
            assert_eq!(put.status(), 200);
            let result = client
                .get_object_acl(&GetObjectAclRequest {
                    bucket: Some(bucket.clone()),
                    key: Some(key.clone()),
                    ..Default::default()
                })
                .await
                .expect("get_object_acl failed");
            assert_eq!(result.acl(), "public-read");
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 403);
            assert_eq!(e.error_code(), "AccessDenied");
        }
    }

    // Set private explicitly and verify the put/get roundtrip.
    client
        .put_object_acl(&PutObjectAclRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            object_acl: Some("private".to_string()),
            ..Default::default()
        })
        .await
        .expect("put_object_acl private failed");
    let result = client
        .get_object_acl(&GetObjectAclRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_acl failed");
    assert_eq!(result.acl(), "private");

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
async fn test_get_object_acl_nonexistent() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .get_object_acl(&GetObjectAclRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("get_object_acl for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_acl_invalid_value() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("acl-invalid");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "acl invalid test").await;

    let err = client
        .put_object_acl(&PutObjectAclRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            object_acl: Some("not-a-valid-acl".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("invalid acl should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert!(!e.error_code().is_empty());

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
