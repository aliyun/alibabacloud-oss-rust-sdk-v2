// Integration tests for the bucket transfer acceleration operations:
// PutBucketTransferAcceleration and GetBucketTransferAcceleration, which manage whether a
// bucket is served through the acceleration endpoint.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    GetBucketInfoRequest, GetBucketTransferAccelerationRequest,
    PutBucketTransferAccelerationRequest, TransferAccelerationConfiguration,
};

fn configuration(enabled: Option<bool>) -> TransferAccelerationConfiguration {
    TransferAccelerationConfiguration { enabled }
}

/// Writes the flag, which is the only state the container carries.
async fn put_enabled(client: &Client, bucket: &str, enabled: bool) {
    let result = client
        .put_bucket_transfer_acceleration(&PutBucketTransferAccelerationRequest {
            bucket: Some(bucket.to_string()),
            transfer_acceleration_configuration: Some(configuration(Some(enabled))),
            ..Default::default()
        })
        .await
        .expect("put_bucket_transfer_acceleration failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the flag of `bucket`, or `None` when the bucket carries no configuration yet. A
/// bucket whose setting was just written still answers with the previous state until the
/// change reaches the reader.
async fn try_get_enabled(client: &Client, bucket: &str) -> Option<bool> {
    match client
        .get_bucket_transfer_acceleration(&GetBucketTransferAccelerationRequest {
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
                    .transfer_acceleration_configuration
                    .expect("a TransferAccelerationConfiguration body")
                    .enabled
                    .expect("the Enabled element"),
            )
        }
        Err(err) => {
            // Unlike the request payment setting, an unconfigured bucket has no default to
            // report: the read refuses until somebody writes the container.
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 404);
            assert_eq!(e.error_code(), "NoSuchTransferAccelerationConfiguration");
            assert_eq!(e.ec(), "0028-00000004");
            None
        }
    }
}

/// Waits until the bucket reports `expected`, so a test never reads a setting the previous
/// PUT has not published yet.
async fn wait_enabled(client: &Client, bucket: &str, expected: bool) {
    for _ in 0..20 {
        if try_get_enabled(client, bucket).await == Some(expected) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the transfer acceleration of {bucket} never settled on {expected}");
}

/// `GetBucketInfo` words the same setting, and propagates it the same way.
async fn wait_info_flag(client: &Client, bucket: &str, expected: &str) {
    for _ in 0..20 {
        let info = client
            .get_bucket_info(&GetBucketInfoRequest {
                bucket: Some(bucket.to_string()),
                ..Default::default()
            })
            .await
            .expect("get_bucket_info failed");
        let flag = info
            .bucket_info
            .expect("a Bucket element")
            .transfer_acceleration
            .expect("the TransferAcceleration element");
        if flag == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the transfer acceleration of {bucket} never settled in GetBucketInfo");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_transfer_acceleration() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket nobody configured refuses the read, while the bucket info words the absence
    // as a state of its own.
    assert!(try_get_enabled(&client, &bucket).await.is_none());
    wait_info_flag(&client, &bucket, "Disabled").await;

    put_enabled(&client, &bucket, true).await;
    wait_enabled(&client, &bucket, true).await;
    wait_info_flag(&client, &bucket, "Enabled").await;

    // Disabling is the way the setting goes back: there is no Delete for it. The container
    // stays configured, so the read keeps answering rather than refusing again.
    put_enabled(&client, &bucket, false).await;
    wait_enabled(&client, &bucket, false).await;
    wait_info_flag(&client, &bucket, "Disabled").await;

    delete_bucket(&client, &bucket).await;
}

/// The write carries the whole container, and the service is the one that judges it: a body
/// without the `Enabled` element is refused, and the refused write leaves the setting where
/// it was.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_transfer_acceleration_rejects_a_body_without_the_flag() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    put_enabled(&client, &bucket, true).await;
    wait_enabled(&client, &bucket, true).await;

    let err = client
        .put_bucket_transfer_acceleration(&PutBucketTransferAccelerationRequest {
            bucket: Some(bucket.clone()),
            transfer_acceleration_configuration: Some(TransferAccelerationConfiguration::default()),
            ..Default::default()
        })
        .await
        .expect_err("the service should refuse a body without the element");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "MalformedXML");
    assert_eq!(e.ec(), "0028-00000002");

    // The SDK describes the shape faithfully, so the refusal is the service's doing: the
    // configuration still reads back as it was.
    assert_eq!(try_get_enabled(&client, &bucket).await, Some(true));

    // The request layer requires the container, so no request reaches the service.
    let err = client
        .put_bucket_transfer_acceleration(&PutBucketTransferAccelerationRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration is required");
    assert!(
        err.to_string()
            .contains("transfer_acceleration_configuration"),
        "{err}"
    );

    delete_bucket(&client, &bucket).await;
}

/// The `transferAcceleration` subresource only lands in the V1 canonicalized resource when
/// the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_transfer_acceleration_with_the_v1_signature() {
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

    // An unwhitelisted subresource would come back as a signature mismatch rather than as
    // the setting, so both calls passing is what the test is about.
    put_enabled(&v1_client, &bucket, true).await;
    wait_enabled(&v1_client, &bucket, true).await;
    wait_enabled(&client, &bucket, true).await;

    delete_bucket(&client, &bucket).await;
}

/// Both operations name the bucket in the host, so a bucket that is not there is refused
/// before the setting is looked up — and the write is refused that way rather than over the
/// body the way `PutBucketResourceGroup` is.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_transfer_acceleration_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = format!("{}-missing", unique_bucket_name(&cfg.bucket_prefix));

    let err = client
        .get_bucket_transfer_acceleration(&GetBucketTransferAccelerationRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_transfer_acceleration on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");

    let err = client
        .put_bucket_transfer_acceleration(&PutBucketTransferAccelerationRequest {
            bucket: Some(bucket.clone()),
            transfer_acceleration_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_transfer_acceleration on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_transfer_acceleration_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let bad_client = make_client(&cfg, "invalid-ak", "invalid-sk");

    create_bucket(&client, &bucket).await;

    let err = bad_client
        .get_bucket_transfer_acceleration(&GetBucketTransferAccelerationRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_transfer_acceleration with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .put_bucket_transfer_acceleration(&PutBucketTransferAccelerationRequest {
            bucket: Some(bucket.clone()),
            transfer_acceleration_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_transfer_acceleration with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The refused write left the bucket unconfigured.
    assert!(try_get_enabled(&client, &bucket).await.is_none());
    delete_bucket(&client, &bucket).await;
}
