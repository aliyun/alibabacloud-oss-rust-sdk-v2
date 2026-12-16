//! The configuration groups of an agentic bucket — ACL, encryption, versioning, public
//! access block, policy and the bucket space storage quota — driven through the agentic
//! client, each on the bucket this suite shares.
//!
//! Every group reads back what it wrote: the name the client expanded and the
//! sub-resource the request carries land on the same bucket the write addressed. Each group
//! resets the configuration it wrote before the next case runs.

use crate::agentic_env_or_skip;
use crate::common::service_error;

use alibabacloud_oss_sdk_rust_v2::agentic::{
    DeleteAgenticBucketEncryptionRequest, DeleteAgenticBucketPolicyRequest,
    DeleteAgenticBucketPublicAccessBlockRequest, DeleteAgenticBucketStorageQuotaRequest,
    GetAgenticBucketAclRequest, GetAgenticBucketEncryptionRequest, GetAgenticBucketPolicyRequest,
    GetAgenticBucketPublicAccessBlockRequest, GetAgenticBucketStorageQuotaRequest,
    GetAgenticBucketVersioningRequest, PutAgenticBucketAclRequest,
    PutAgenticBucketEncryptionRequest, PutAgenticBucketPolicyRequest,
    PutAgenticBucketPublicAccessBlockRequest, PutAgenticBucketStorageQuotaRequest,
    PutAgenticBucketVersioningRequest, QuotaConfiguration,
};
use alibabacloud_oss_sdk_rust_v2::models::{
    ApplyServerSideEncryptionByDefault, PublicAccessBlockConfiguration, ServerSideEncryptionRule,
    VersioningConfiguration,
};

/// A DELETE that resets a configuration answers with either 200 or 204.
fn assert_deleted(status: i32) {
    assert!(
        status == 200 || status == 204,
        "unexpected delete status {status}"
    );
}

#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_acl() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let result = client
        .put_agentic_bucket_acl(&PutAgenticBucketAclRequest {
            bucket: Some(bucket.clone()),
            acl: Some("private".to_string()),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_acl failed");
    assert_eq!(result.status(), 200);

    let result = client
        .get_agentic_bucket_acl(&GetAgenticBucketAclRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket_acl failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.acl(), "private");
    assert!(result.access_control_policy.is_some());

    // An ACL the service will not write is refused. Some accounts forbid a public ACL.
    let public_acl = PutAgenticBucketAclRequest {
        bucket: Some(bucket.clone()),
        acl: Some("public-read".to_string()),
        ..Default::default()
    };
    match client.put_agentic_bucket_acl(&public_acl).await {
        Ok(result) => assert_eq!(result.status(), 200),
        Err(err) => {
            let error = service_error(err.as_ref());
            assert!(
                error.status_code() == 403 || error.status_code() == 400,
                "unexpected refusal of a public ACL: {error}"
            );
        }
    }
    // Leave the bucket readable by its owner alone again, whatever the answer above was.
    let _ = client
        .put_agentic_bucket_acl(&PutAgenticBucketAclRequest {
            bucket: Some(bucket.clone()),
            acl: Some("private".to_string()),
            ..Default::default()
        })
        .await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_encryption() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let result = client
        .put_agentic_bucket_encryption(&PutAgenticBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            server_side_encryption_rule: Some(ServerSideEncryptionRule {
                apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                    sse_algorithm: Some("AES256".to_string()),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_encryption failed");
    assert_eq!(result.status(), 200);

    let result = client
        .get_agentic_bucket_encryption(&GetAgenticBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket_encryption failed");
    assert_eq!(result.status(), 200);
    let rule = result
        .server_side_encryption_rule
        .expect("a ServerSideEncryptionRule body")
        .apply_server_side_encryption_by_default
        .expect("the rule carries its default method");
    assert_eq!(rule.sse_algorithm.as_deref(), Some("AES256"));
    // The KMS elements belong to another algorithm and come back unset.
    assert_eq!(rule.kms_master_key_id, None);
    assert_eq!(rule.kms_data_encryption, None);

    let result = client
        .delete_agentic_bucket_encryption(&DeleteAgenticBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_agentic_bucket_encryption failed");
    assert_deleted(result.status());
}

#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_versioning() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let result = client
        .put_agentic_bucket_versioning(&PutAgenticBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some("Enabled".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_versioning failed");
    assert_eq!(result.status(), 200);

    let result = client
        .get_agentic_bucket_versioning(&GetAgenticBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket_versioning failed");
    assert_eq!(result.status(), 200);
    assert_eq!(
        result
            .versioning_configuration
            .expect("a VersioningConfiguration body")
            .status
            .as_deref(),
        Some("Enabled")
    );

    // The group has no Delete operation: suspending is as far as the reset goes.
    let result = client
        .put_agentic_bucket_versioning(&PutAgenticBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some("Suspended".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_versioning (suspend) failed");
    assert_eq!(result.status(), 200);
}

#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_public_access_block() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let result = client
        .put_agentic_bucket_public_access_block(&PutAgenticBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            public_access_block_configuration: Some(PublicAccessBlockConfiguration {
                block_public_access: Some(true),
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_public_access_block failed");
    assert_eq!(result.status(), 200);

    let result = client
        .get_agentic_bucket_public_access_block(&GetAgenticBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket_public_access_block failed");
    assert_eq!(result.status(), 200);
    assert_eq!(
        result
            .public_access_block_configuration
            .expect("a PublicAccessBlockConfiguration body")
            .block_public_access,
        Some(true)
    );

    let result = client
        .delete_agentic_bucket_public_access_block(&DeleteAgenticBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_agentic_bucket_public_access_block failed");
    assert_deleted(result.status());
}

/// A policy document is JSON, sent verbatim and read back verbatim. Granting access to
/// everyone needs the bucket's public access block off first.
#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_policy() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let _ = client
        .put_agentic_bucket_public_access_block(&PutAgenticBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            public_access_block_configuration: Some(PublicAccessBlockConfiguration {
                block_public_access: Some(false),
            }),
            ..Default::default()
        })
        .await;

    let policy = format!(
        "{{\"Version\":\"1\",\"Statement\":[{{\"Effect\":\"Allow\",\"Action\":[\"oss:GetObject\"],\
         \"Principal\":[\"*\"],\"Resource\":[\"acs:oss:*:{}:*\"]}}]}}",
        env.account_id
    );
    let result = client
        .put_agentic_bucket_policy(&PutAgenticBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            body: Some(policy.clone()),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_policy failed");
    assert_eq!(result.status(), 200);

    let result = client
        .get_agentic_bucket_policy(&GetAgenticBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket_policy failed");
    assert_eq!(result.status(), 200);
    let body = result.body.expect("the policy document comes back");
    assert!(body.contains("oss:GetObject"), "{body}");

    let result = client
        .delete_agentic_bucket_policy(&DeleteAgenticBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_agentic_bucket_policy failed");
    assert_deleted(result.status());

    // A document the service cannot parse is the service's to refuse.
    let err = client
        .put_agentic_bucket_policy(&PutAgenticBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            body: Some("not json".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("a policy that is not JSON should be refused");
    assert_ne!(service_error(err.as_ref()).status_code(), 0);
}

/// The quota is the default a bucket space of the agentic bucket starts with; it is
/// written, read and reset on the parent.
#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_storage_quota() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;
    let quota = 10737418240i64;

    let result = client
        .put_agentic_bucket_storage_quota(&PutAgenticBucketStorageQuotaRequest {
            bucket: Some(bucket.clone()),
            quota_configuration: Some(QuotaConfiguration {
                storage_quota: Some(quota),
                mode: Some("Strict".to_string()),
                current_usage: None,
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_storage_quota failed");
    assert_eq!(result.status(), 200);

    let result = client
        .get_agentic_bucket_storage_quota(&GetAgenticBucketStorageQuotaRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket_storage_quota failed");
    assert_eq!(result.status(), 200);
    let read = result
        .quota_configuration
        .expect("a QuotaConfiguration body");
    assert_eq!(read.storage_quota, Some(quota));
    assert_eq!(read.mode.as_deref(), Some("Strict"));

    let result = client
        .delete_agentic_bucket_storage_quota(&DeleteAgenticBucketStorageQuotaRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_agentic_bucket_storage_quota failed");
    assert_deleted(result.status());
}

/// The quota calls of a bucket that was never created are answered by the service, not by
/// the client, and the answer is the same for all three of them.
#[tokio::test]
#[serial_test::serial]
async fn test_agentic_bucket_storage_quota_on_a_missing_bucket() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = env.bucket_name();

    let err = client
        .put_agentic_bucket_storage_quota(&PutAgenticBucketStorageQuotaRequest {
            bucket: Some(bucket.clone()),
            quota_configuration: Some(QuotaConfiguration {
                storage_quota: Some(10737418240),
                mode: Some("Strict".to_string()),
                current_usage: None,
            }),
            ..Default::default()
        })
        .await
        .expect_err("a missing agentic bucket has no quota to write");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);

    let err = client
        .get_agentic_bucket_storage_quota(&GetAgenticBucketStorageQuotaRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("a missing agentic bucket has no quota to read");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);

    let err = client
        .delete_agentic_bucket_storage_quota(&DeleteAgenticBucketStorageQuotaRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("a missing agentic bucket has no quota to reset");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);
}
