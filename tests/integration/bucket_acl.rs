// Integration tests for bucket ACL operations: PutBucketAcl, GetBucketAcl.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{GetBucketAclRequest, PutBucketAclRequest};

async fn assert_acl(
    client: &alibabacloud_oss_sdk_rust_v2::client::Client,
    bucket: &str,
    acl: &str,
) {
    let result = client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_acl failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.acl(), acl);
    let policy = result
        .access_control_policy
        .as_ref()
        .expect("access_control_policy missing");
    assert!(policy.owner.is_some());
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_acl() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A new bucket defaults to private.
    assert_acl(&client, &bucket, "private").await;

    // Set public-read. Some test accounts forbid public bucket ACLs; in that
    // case the service must answer 403 AccessDenied.
    match client
        .put_bucket_acl(&PutBucketAclRequest {
            bucket: Some(bucket.clone()),
            acl: Some("public-read".to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(put) => {
            assert_eq!(put.status(), 200);
            assert_acl(&client, &bucket, "public-read").await;

            // Revert to private and verify.
            client
                .put_bucket_acl(&PutBucketAclRequest {
                    bucket: Some(bucket.clone()),
                    acl: Some("private".to_string()),
                    ..Default::default()
                })
                .await
                .expect("put_bucket_acl revert failed");
            assert_acl(&client, &bucket, "private").await;
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 403);
            assert_eq!(e.error_code(), "AccessDenied");
        }
    }

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_acl_invalid_value() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .put_bucket_acl(&PutBucketAclRequest {
            bucket: Some(bucket.clone()),
            acl: Some("not-a-valid-acl".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("invalid acl should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert!(!e.error_code().is_empty());

    delete_bucket(&client, &bucket).await;
}
