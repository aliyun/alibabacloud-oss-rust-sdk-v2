// Integration tests for object ACL operations: PutObjectAcl, GetObjectAcl.

mod common;

use common::*;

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
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("get_object_acl failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert_eq!(result.acl.as_deref(), Some("default"));
    assert!(result.owner.is_some());

    // Set public-read. Some test accounts forbid public object ACLs; in that
    // case the service must answer 403 AccessDenied.
    match client
        .put_object_acl(&PutObjectAclRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            acl: "public-read".to_string(),
            ..Default::default()
        })
        .await
    {
        Ok(put) => {
            assert_eq!(put.common.status, http::StatusCode::OK);
            let result = client
                .get_object_acl(&GetObjectAclRequest {
                    bucket: bucket.clone(),
                    key: key.clone(),
                    ..Default::default()
                })
                .await
                .expect("get_object_acl failed");
            assert_eq!(result.acl.as_deref(), Some("public-read"));
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code, http::StatusCode::FORBIDDEN);
            assert_eq!(e.code, "AccessDenied");
        }
    }

    // Set private explicitly and verify the put/get roundtrip.
    client
        .put_object_acl(&PutObjectAclRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            acl: "private".to_string(),
            ..Default::default()
        })
        .await
        .expect("put_object_acl private failed");
    let result = client
        .get_object_acl(&GetObjectAclRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("get_object_acl failed");
    assert_eq!(result.acl.as_deref(), Some("private"));

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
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
            bucket: bucket.clone(),
            key: "no-such-key.txt".to_string(),
            ..Default::default()
        })
        .await
        .expect_err("get_object_acl for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchKey");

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
            bucket: bucket.clone(),
            key: key.clone(),
            acl: "not-a-valid-acl".to_string(),
            ..Default::default()
        })
        .await
        .expect_err("invalid acl should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::BAD_REQUEST);
    assert!(!e.code.is_empty());

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}
