// Integration tests for the public access block operations: the account-level Put/Get/Delete and
// the bucket-level Put/Get/Delete, which manage whether the resources that grant access to
// everyone — a public-read ACL, a policy statement for everyone — are served.
//
// The account setting belongs to whoever the credentials act for, so the tests that touch it read it
// first and put it back at the end, and every test in the module runs serialized.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketPublicAccessBlockRequest, DeletePublicAccessBlockRequest, GetBucketInfoRequest,
    GetBucketPublicAccessBlockRequest, GetPublicAccessBlockRequest, PublicAccessBlockConfiguration,
    PutBucketPublicAccessBlockRequest, PutPublicAccessBlockRequest,
};

fn configuration(block: Option<bool>) -> PublicAccessBlockConfiguration {
    PublicAccessBlockConfiguration {
        block_public_access: block,
    }
}

/// Writes the account-wide flag. The request carries no bucket, which is what tells the service the
/// account rather than one bucket is meant.
async fn put_account(client: &Client, block: bool) {
    let result = client
        .put_public_access_block(&PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(configuration(Some(block))),
            ..Default::default()
        })
        .await
        .expect("put_public_access_block failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the account-wide flag, which the account always has.
async fn get_account(client: &Client) -> bool {
    let result = client
        .get_public_access_block(&GetPublicAccessBlockRequest::default())
        .await
        .expect("get_public_access_block failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .public_access_block_configuration
        .expect("a PublicAccessBlockConfiguration body")
        .block_public_access
        .expect("the BlockPublicAccess element")
}

/// Takes the account-wide setting away, which is the account default of serving the resources that
/// grant access to everyone. Answered without a body.
async fn delete_account(client: &Client) {
    let result = client
        .delete_public_access_block(&DeletePublicAccessBlockRequest::default())
        .await
        .expect("delete_public_access_block failed");
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Writes the flag of one bucket.
async fn put_bucket(client: &Client, bucket: &str, block: bool) {
    let result = client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            bucket: Some(bucket.to_string()),
            public_access_block_configuration: Some(configuration(Some(block))),
            ..Default::default()
        })
        .await
        .expect("put_bucket_public_access_block failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the flag of `bucket`, which the setting always has.
async fn get_bucket(client: &Client, bucket: &str) -> bool {
    let result = client
        .get_bucket_public_access_block(&GetBucketPublicAccessBlockRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_public_access_block failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .public_access_block_configuration
        .expect("a PublicAccessBlockConfiguration body")
        .block_public_access
        .expect("the BlockPublicAccess element")
}

/// Takes the bucket's own container away. Answered without a body.
async fn delete_bucket_setting(client: &Client, bucket: &str) {
    let result = client
        .delete_bucket_public_access_block(&DeleteBucketPublicAccessBlockRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_public_access_block failed");
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// The same flag on the `GetBucketInfo` container, which is the second read of the bucket setting.
async fn bucket_info_flag(client: &Client, bucket: &str) -> Option<bool> {
    let info = client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_info failed");
    info.bucket_info
        .expect("a Bucket container in the answer")
        .block_public_access
}

/// Waits until the bucket-level read reports `expected`, so a test never reads a setting the
/// previous write has not published yet.
async fn wait_bucket(client: &Client, bucket: &str, expected: bool) {
    for _ in 0..20 {
        if get_bucket(client, bucket).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the public access block setting of {bucket} never settled on {expected}");
}

/// Waits until the account-level read reports `expected`.
async fn wait_account(client: &Client, expected: bool) {
    for _ in 0..20 {
        if get_account(client).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the account public access block setting never settled on {expected}");
}

/// Waits until `GetBucketInfo` carries the flag, which is how the test knows the second read sees
/// the state the write published rather than a stale container.
async fn wait_bucket_info(client: &Client, bucket: &str, expected: bool) {
    for _ in 0..20 {
        if bucket_info_flag(client, bucket).await == Some(expected) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("GetBucketInfo never reported block public access {expected} for {bucket}");
}

/// Puts the account back the way the test found it. The delete is the reset, so a setting that was
/// off needs nothing further than the delete it already got.
async fn restore_account(client: &Client, original: bool) {
    if original {
        put_account(client, true).await;
        wait_account(client, true).await;
    } else {
        delete_account(client).await;
        wait_account(client, false).await;
    }
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_public_access_block() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let original = get_account(&client).await;

    put_account(&client, true).await;
    wait_account(&client, true).await;

    // Turning it off is a write of its own, and the delete is the other way back: both leave the
    // account reading false.
    put_account(&client, false).await;
    wait_account(&client, false).await;

    delete_account(&client).await;
    wait_account(&client, false).await;

    restore_account(&client, original).await;
}

/// The bucket flag is the one a caller reads twice: from its own subresource and from the
/// `GetBucketInfo` container, which have to agree.
#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_bucket_public_access_block() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_bucket(&client, &bucket, true).await;
    wait_bucket(&client, &bucket, true).await;
    wait_bucket_info(&client, &bucket, true).await;

    put_bucket(&client, &bucket, false).await;
    wait_bucket(&client, &bucket, false).await;
    wait_bucket_info(&client, &bucket, false).await;

    // The delete takes the container away and the read keeps answering: the bucket reads false the
    // way an unconfigured bucket does, rather than the read refusing.
    delete_bucket_setting(&client, &bucket).await;
    wait_bucket(&client, &bucket, false).await;

    delete_bucket(&client, &bucket).await;
}

/// Both writes carry the whole container, and the service is the one that judges it: a container
/// that leaves the flag out is refused at both levels, and the refused writes leave both settings
/// where they were.
#[tokio::test]
#[serial_test::serial]
async fn test_public_access_block_rejects_a_container_without_the_flag() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    let account = get_account(&client).await;
    put_bucket(&client, &bucket, true).await;
    wait_bucket(&client, &bucket, true).await;

    let err = client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            public_access_block_configuration: Some(PublicAccessBlockConfiguration::default()),
            ..Default::default()
        })
        .await
        .expect_err("the service should refuse a container without the element");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "MalformedXML");

    let err = client
        .put_public_access_block(&PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(PublicAccessBlockConfiguration::default()),
            ..Default::default()
        })
        .await
        .expect_err("the service should refuse a container without the element");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "MalformedXML");

    assert!(get_bucket(&client, &bucket).await);
    assert_eq!(get_account(&client).await, account);

    // The request layer requires the bucket and the container, so no request reaches the service.
    let err = client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("the bucket is required");
    assert!(err.to_string().contains("bucket"), "{err}");

    let err = client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration is required");
    assert!(
        err.to_string()
            .contains("public_access_block_configuration"),
        "{err}"
    );

    let err = client
        .put_public_access_block(&PutPublicAccessBlockRequest::default())
        .await
        .expect_err("the configuration is required");
    assert!(
        err.to_string()
            .contains("public_access_block_configuration"),
        "{err}"
    );

    delete_bucket(&client, &bucket).await;
}

/// The `publicAccessBlock` subresource only lands in the V1 canonicalized resource when the signer
/// whitelists it, at both levels and with the body-less delete too.
#[tokio::test]
#[serial_test::serial]
async fn test_public_access_block_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let v1_client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );

    create_bucket(&client, &bucket).await;
    let original = get_account(&client).await;

    // An unwhitelisted subresource would come back as a signature mismatch rather than as the
    // setting, so both levels passing is what the test is about.
    put_bucket(&v1_client, &bucket, true).await;
    wait_bucket(&v1_client, &bucket, true).await;
    wait_bucket(&client, &bucket, true).await;
    delete_bucket_setting(&v1_client, &bucket).await;
    wait_bucket(&v1_client, &bucket, false).await;

    put_account(&v1_client, true).await;
    wait_account(&v1_client, true).await;
    wait_account(&client, true).await;

    restore_account(&v1_client, original).await;
    delete_bucket(&client, &bucket).await;
}

/// The bucket operations name the bucket in the host, so a bucket that is not there is refused
/// before the setting is looked up — including the delete, which carries no body to complain about.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_public_access_block_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = format!("{}-missing", unique_bucket_name(&cfg.bucket_prefix));

    let err = client
        .get_bucket_public_access_block(&GetBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_public_access_block on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");

    let err = client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_public_access_block on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_bucket_public_access_block(&DeleteBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("delete_bucket_public_access_block on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}

#[tokio::test]
#[serial_test::serial]
async fn test_public_access_block_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let bad_client = make_client(&cfg, "invalid-ak", "invalid-sk");

    create_bucket(&client, &bucket).await;
    let account = get_account(&client).await;
    let block = get_bucket(&client, &bucket).await;

    let err = bad_client
        .get_bucket_public_access_block(&GetBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_public_access_block with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");
    assert_eq!(e.ec(), "0002-00000902");

    let err = bad_client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_public_access_block with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .delete_bucket_public_access_block(&DeleteBucketPublicAccessBlockRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("delete_bucket_public_access_block with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .get_public_access_block(&GetPublicAccessBlockRequest::default())
        .await
        .expect_err("get_public_access_block with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .put_public_access_block(&PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(configuration(Some(!account))),
            ..Default::default()
        })
        .await
        .expect_err("put_public_access_block with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .delete_public_access_block(&DeletePublicAccessBlockRequest::default())
        .await
        .expect_err("delete_public_access_block with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The refused writes left both settings where they were.
    assert_eq!(get_account(&client).await, account);
    assert_eq!(get_bucket(&client, &bucket).await, block);

    delete_bucket(&client, &bucket).await;
}
