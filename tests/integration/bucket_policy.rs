// Integration tests for the bucket policy operations: PutBucketPolicy,
// GetBucketPolicy, DeleteBucketPolicy and GetBucketPolicyStatus, which manage the
// resource policy attached to a bucket and the public-access verdict derived from it.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketPolicyRequest, GetBucketPolicyRequest, GetBucketPolicyStatusRequest,
    PutBucketPolicyRequest,
};

/// A statement that withholds the objects of `bucket` from everyone. An explicit deny
/// is what a policy is usually written for, and it stays within the account's own
/// permissions, so the test account can still read and remove it.
fn deny_policy(bucket: &str) -> String {
    format!(
        "{{\"Version\":\"1\",\"Statement\":[{{\"Effect\":\"Deny\",\"Principal\":[\"*\"],\
         \"Action\":[\"oss:GetObject\"],\"Resource\":[\"acs:oss:*:*:{bucket}/*\"]}}]}}"
    )
}

/// The same shape with the action the first write does not name, so reading it back
/// tells an overwritten policy from the previous one.
fn deny_put_policy(bucket: &str) -> String {
    format!(
        "{{\"Version\":\"1\",\"Statement\":[{{\"Effect\":\"Deny\",\"Principal\":[\"*\"],\
         \"Action\":[\"oss:PutObject\"],\"Resource\":[\"acs:oss:*:*:{bucket}/*\"]}}]}}"
    )
}

async fn put_policy(client: &Client, bucket: &str, document: String) {
    let result = client
        .put_bucket_policy(&PutBucketPolicyRequest {
            bucket: Some(bucket.to_string()),
            body: Some(document),
            ..Default::default()
        })
        .await
        .expect("put_bucket_policy failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the policy of `bucket`. A bucket whose policy was just written, or just
/// removed, still answers with the previous state until the change reaches the reader.
async fn try_get_policy(client: &Client, bucket: &str) -> Option<String> {
    match client
        .get_bucket_policy(&GetBucketPolicyRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            assert!(result.headers().get("x-oss-request-id").is_some());
            Some(result.body.expect("a policy body"))
        }
        Err(err) => {
            // Unlike the policy status, the policy itself has nothing to report while
            // the bucket carries none.
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 404);
            assert_eq!(e.error_code(), "NoSuchBucketPolicy");
            None
        }
    }
}

/// Waits until the bucket reports a policy that satisfies `ready`, so a test never
/// reads a document the previous PUT has not published yet.
async fn wait_policy<F>(client: &Client, bucket: &str, ready: F) -> String
where
    F: Fn(&str) -> bool,
{
    for _ in 0..20 {
        if let Some(body) = try_get_policy(client, bucket).await {
            if ready(&body) {
                return body;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the policy of {bucket} never settled");
}

/// Waits until the bucket stops answering with a policy, which is what a successful
/// DELETE leaves behind.
async fn wait_policy_absent(client: &Client, bucket: &str) {
    for _ in 0..20 {
        if try_get_policy(client, bucket).await.is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the policy of {bucket} was never removed");
}

/// Reads the public-access verdict, which is derived from the policy the bucket carries
/// rather than stored beside it.
async fn get_policy_status(client: &Client, bucket: &str) -> bool {
    let result = client
        .get_bucket_policy_status(&GetBucketPolicyStatusRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_policy_status failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .policy_status
        .expect("a PolicyStatus body")
        .is_public
        .expect("the IsPublic element")
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_bucket_policy() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket that carries no policy refuses the read, but the verdict on that state is
    // still readable: not public.
    assert!(try_get_policy(&client, &bucket).await.is_none());
    assert!(!get_policy_status(&client, &bucket).await);

    let document = deny_policy(&bucket);
    put_policy(&client, &bucket, document.clone()).await;
    // The document comes back verbatim, so the caller can compare it with what it wrote.
    let read = wait_policy(&client, &bucket, |body| body == document).await;
    assert_eq!(read, document);
    // A deny grants no access to anyone, so the bucket is not public.
    assert!(!get_policy_status(&client, &bucket).await);

    let result = client
        .delete_bucket_policy(&DeleteBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_policy failed");
    // The service answers a successful DELETE with an empty 204.
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
    assert!(result.headers().get("date").is_some());
    wait_policy_absent(&client, &bucket).await;

    // Deleting a policy that is already gone is accepted the same way.
    let result = client
        .delete_bucket_policy(&DeleteBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_policy failed on a bucket without a policy");
    assert_eq!(result.status(), 204);
    assert!(!get_policy_status(&client, &bucket).await);

    delete_bucket(&client, &bucket).await;
}

/// A second PUT replaces the whole policy rather than adding to it.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_policy_overwrites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let first = deny_policy(&bucket);
    put_policy(&client, &bucket, first.clone()).await;
    wait_policy(&client, &bucket, |body| body == first).await;

    let second = deny_put_policy(&bucket);
    put_policy(&client, &bucket, second.clone()).await;
    let read = wait_policy(&client, &bucket, |body| body == second).await;
    // The statement of the first document is gone rather than merged in.
    assert_eq!(read, second);
    assert!(!read.contains("oss:GetObject"), "{read}");

    delete_bucket(&client, &bucket).await;
}

/// A document the service cannot parse is the service's rejection to make, and the SDK
/// passes the body through untouched either way.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_policy_rejects_a_document_that_is_not_json() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for document in [
        "<Policy/>".to_string(),
        r#"{"Version":"1","Statement":"not-an-array"}"#.to_string(),
        // A statement list that names nothing is not a policy either.
        r#"{"Version":"1","Statement":[]}"#.to_string(),
    ] {
        let err = client
            .put_bucket_policy(&PutBucketPolicyRequest {
                bucket: Some(bucket.clone()),
                body: Some(document),
                ..Default::default()
            })
            .await
            .expect_err("a document that is not a policy should be refused");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400);
        assert_eq!(e.error_code(), "InvalidPolicyDocument");
    }

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `policy` and `policyStatus` subresources, which only land
/// in the canonicalized resource when the signer whitelists them.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_policy_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let document = deny_policy(&bucket);
    put_policy(&client, &bucket, document.clone()).await;
    wait_policy(&client, &bucket, |body| body == document).await;
    assert!(!get_policy_status(&client, &bucket).await);

    let result = client
        .delete_bucket_policy(&DeleteBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_policy failed with a V1 signature");
    assert_eq!(result.status(), 204);
    wait_policy_absent(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A statement that opens the bucket to anonymous reads is what would flip `IsPublic` to
/// `true`, and this account refuses it outright: the refusal is asserted here, and the
/// public verdict needs the public access block setting of the bucket, which the SDK does
/// not expose yet.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_policy_refuses_a_public_statement() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let document = format!(
        "{{\"Version\":\"1\",\"Statement\":[{{\"Effect\":\"Allow\",\"Principal\":[\"*\"],\
         \"Action\":[\"oss:GetObject\"],\"Resource\":[\"acs:oss:*:*:{bucket}/*\"]}}]}}"
    );
    let err = client
        .put_bucket_policy(&PutBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            body: Some(document),
            ..Default::default()
        })
        .await
        .expect_err("a policy that grants anonymous access should be refused");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "AccessDenied");
    assert!(!get_policy_status(&client, &bucket).await);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_policy_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_policy(&PutBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            body: Some(deny_policy(&bucket)),
            ..Default::default()
        })
        .await
        .expect_err("the policy of a missing bucket should not be writable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_policy(&GetBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the policy of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_bucket_policy(&DeleteBucketPolicyRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the policy of a missing bucket should not be deletable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_policy_status(&GetBucketPolicyStatusRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the status of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
