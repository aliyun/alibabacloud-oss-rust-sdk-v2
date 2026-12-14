// Integration tests for the bucket encryption operations: PutBucketEncryption,
// GetBucketEncryption and DeleteBucketEncryption, which manage the default
// server-side encryption method of a bucket.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    ApplyServerSideEncryptionByDefault, DeleteBucketEncryptionRequest, GetBucketEncryptionRequest,
    PutBucketEncryptionRequest, ServerSideEncryptionRule,
};

fn encryption(sse_algorithm: &str) -> ServerSideEncryptionRule {
    ServerSideEncryptionRule {
        apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
            sse_algorithm: Some(sse_algorithm.to_string()),
            ..Default::default()
        }),
    }
}

async fn put_encryption(client: &Client, bucket: &str, rule: ServerSideEncryptionRule) {
    let result = client
        .put_bucket_encryption(&PutBucketEncryptionRequest {
            bucket: Some(bucket.to_string()),
            server_side_encryption_rule: Some(rule),
            ..Default::default()
        })
        .await
        .expect("put_bucket_encryption failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the encryption rule of `bucket`. A bucket whose rule was just written, or
/// just removed, still answers with the previous state until the change reaches the
/// reader.
async fn try_get_encryption(client: &Client, bucket: &str) -> Option<ServerSideEncryptionRule> {
    match client
        .get_bucket_encryption(&GetBucketEncryptionRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            assert!(result.headers().get("x-oss-request-id").is_some());
            Some(
                result
                    .server_side_encryption_rule
                    .expect("a ServerSideEncryptionRule body"),
            )
        }
        Err(err) => {
            // Unlike logging, the subresource has no state to report while it is off.
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 404);
            assert_eq!(e.error_code(), "NoSuchServerSideEncryptionRule");
            None
        }
    }
}

/// Waits until the bucket reports a rule that satisfies `ready`, so a test never
/// reads a configuration the previous PUT has not published yet.
async fn wait_encryption<F>(
    client: &Client,
    bucket: &str,
    ready: F,
) -> ApplyServerSideEncryptionByDefault
where
    F: Fn(&ApplyServerSideEncryptionByDefault) -> bool,
{
    for _ in 0..20 {
        if let Some(by_default) = try_get_encryption(client, bucket)
            .await
            .and_then(|rule| rule.apply_server_side_encryption_by_default)
        {
            if ready(&by_default) {
                return by_default;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the encryption rule of {bucket} never settled");
}

/// Waits until the bucket stops answering with a rule, which is what a successful
/// DELETE leaves behind.
async fn wait_encryption_absent(client: &Client, bucket: &str) {
    for _ in 0..20 {
        if try_get_encryption(client, bucket).await.is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the encryption rule of {bucket} was never removed");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_bucket_encryption() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket that never configured a rule refuses the read.
    assert!(try_get_encryption(&client, &bucket).await.is_none());

    put_encryption(&client, &bucket, encryption("AES256")).await;
    let rule = wait_encryption(&client, &bucket, |state| {
        state.sse_algorithm.as_deref() == Some("AES256")
    })
    .await;
    // The KMS elements belong to another algorithm, so they come back unset.
    assert_eq!(rule.kms_master_key_id, None);
    assert_eq!(rule.kms_data_encryption, None);

    // A second PUT replaces the algorithm, and KMS works with the default key of the
    // account as long as no key id is written.
    put_encryption(
        &client,
        &bucket,
        ServerSideEncryptionRule {
            apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                sse_algorithm: Some("KMS".to_string()),
                kms_data_encryption: Some("SM4".to_string()),
                ..Default::default()
            }),
        },
    )
    .await;
    let rule = wait_encryption(&client, &bucket, |state| {
        state.kms_data_encryption.as_deref() == Some("SM4")
    })
    .await;
    assert_eq!(rule.sse_algorithm.as_deref(), Some("KMS"));

    let result = client
        .delete_bucket_encryption(&DeleteBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_encryption failed");
    // The service answers a successful DELETE with an empty 204.
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
    assert!(result.headers().get("date").is_some());
    wait_encryption_absent(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A second PUT replaces the whole rule, including the elements the new body leaves
/// out.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_encryption_overwrites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_encryption(
        &client,
        &bucket,
        ServerSideEncryptionRule {
            apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                sse_algorithm: Some("KMS".to_string()),
                kms_master_key_id: Some("0e0f0f0e-0000-0000-0000-000000000000".to_string()),
                kms_data_encryption: Some("SM4".to_string()),
            }),
        },
    )
    .await;
    let rule = wait_encryption(&client, &bucket, |state| state.kms_master_key_id.is_some()).await;
    assert_eq!(rule.sse_algorithm.as_deref(), Some("KMS"));
    assert_eq!(
        rule.kms_master_key_id.as_deref(),
        Some("0e0f0f0e-0000-0000-0000-000000000000")
    );

    // The KMS elements are dropped rather than kept alongside the new algorithm.
    put_encryption(&client, &bucket, encryption("AES256")).await;
    let rule = wait_encryption(&client, &bucket, |state| {
        state.sse_algorithm.as_deref() == Some("AES256") && state.kms_data_encryption.is_none()
    })
    .await;
    assert_eq!(rule.kms_master_key_id, None);
    assert_eq!(rule.kms_data_encryption, None);

    let result = client
        .delete_bucket_encryption(&DeleteBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_encryption failed");
    assert_eq!(result.status(), 204);
    wait_encryption_absent(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A rule without an algorithm is a shape the SDK is willing to serialize, and the
/// service is the one that refuses it.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_encryption_rejects_a_rule_without_an_algorithm() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for rule in [
        ServerSideEncryptionRule::default(),
        ServerSideEncryptionRule {
            apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                kms_master_key_id: Some("key-id-1234".to_string()),
                ..Default::default()
            }),
        },
    ] {
        let err = client
            .put_bucket_encryption(&PutBucketEncryptionRequest {
                bucket: Some(bucket.clone()),
                server_side_encryption_rule: Some(rule),
                ..Default::default()
            })
            .await
            .expect_err("a rule without an algorithm should be refused");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400);
        assert_eq!(e.error_code(), "MalformedXML");
    }

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `encryption` subresource, which only lands in the
/// canonicalized resource when the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_encryption_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_encryption(&client, &bucket, encryption("AES256")).await;
    let rule = wait_encryption(&client, &bucket, |state| {
        state.sse_algorithm.as_deref() == Some("AES256")
    })
    .await;
    assert_eq!(rule.sse_algorithm.as_deref(), Some("AES256"));

    let result = client
        .delete_bucket_encryption(&DeleteBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_encryption failed with a V1 signature");
    assert_eq!(result.status(), 204);
    wait_encryption_absent(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_encryption_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_encryption(&PutBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            server_side_encryption_rule: Some(encryption("AES256")),
            ..Default::default()
        })
        .await
        .expect_err("the rule of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_encryption(&GetBucketEncryptionRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the rule of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_bucket_encryption(&DeleteBucketEncryptionRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the rule of a missing bucket should not be deletable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
