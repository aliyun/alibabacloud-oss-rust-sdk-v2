// Integration tests for bucket ACL operations: PutBucketAcl, GetBucketAcl.

mod common;

use common::*;

use alibabacloud_oss_sdk_rust_v2::models::{GetBucketAclRequest, PutBucketAclRequest};

async fn assert_acl(
    client: &alibabacloud_oss_sdk_rust_v2::client::Client,
    bucket: &str,
    acl: &str,
) {
    let result = client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: bucket.to_string(),
            ..Default::default()
        })
        .await
        .expect("get_bucket_acl failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert_eq!(result.acl.as_deref(), Some(acl));
    assert!(result.owner.is_some());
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
            bucket: bucket.clone(),
            bucket_acl_type: "public-read".to_string(),
            ..Default::default()
        })
        .await
    {
        Ok(put) => {
            assert_eq!(put.common.status, http::StatusCode::OK);
            assert_acl(&client, &bucket, "public-read").await;

            // Revert to private and verify.
            client
                .put_bucket_acl(&PutBucketAclRequest {
                    bucket: bucket.clone(),
                    bucket_acl_type: "private".to_string(),
                    ..Default::default()
                })
                .await
                .expect("put_bucket_acl revert failed");
            assert_acl(&client, &bucket, "private").await;
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code, http::StatusCode::FORBIDDEN);
            assert_eq!(e.code, "AccessDenied");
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
            bucket: bucket.clone(),
            bucket_acl_type: "not-a-valid-acl".to_string(),
            ..Default::default()
        })
        .await
        .expect_err("invalid acl should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::BAD_REQUEST);
    assert!(!e.code.is_empty());

    delete_bucket(&client, &bucket).await;
}
