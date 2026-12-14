// Integration tests for the bucket archive direct read operations: PutBucketArchiveDirectRead
// and GetBucketArchiveDirectRead, which manage whether the Archive objects of a bucket are read
// in real time rather than after a restore.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    ArchiveDirectReadConfiguration, GetBucketArchiveDirectReadRequest,
    PutBucketArchiveDirectReadRequest,
};

fn configuration(enabled: Option<bool>) -> ArchiveDirectReadConfiguration {
    ArchiveDirectReadConfiguration { enabled }
}

/// Writes the flag, which is the only state the container carries.
async fn put_enabled(client: &Client, bucket: &str, enabled: bool) {
    let result = client
        .put_bucket_archive_direct_read(&PutBucketArchiveDirectReadRequest {
            bucket: Some(bucket.to_string()),
            archive_direct_read_configuration: Some(configuration(Some(enabled))),
            ..Default::default()
        })
        .await
        .expect("put_bucket_archive_direct_read failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the flag of `bucket`, which the setting always has.
async fn get_enabled(client: &Client, bucket: &str) -> bool {
    let result = client
        .get_bucket_archive_direct_read(&GetBucketArchiveDirectReadRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_archive_direct_read failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .archive_direct_read_configuration
        .expect("an ArchiveDirectReadConfiguration body")
        .enabled
        .expect("the Enabled element")
}

/// Waits until the bucket reports `expected`, so a test never reads a setting the previous PUT
/// has not published yet.
async fn wait_enabled(client: &Client, bucket: &str, expected: bool) {
    for _ in 0..20 {
        if get_enabled(client, bucket).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the archive direct read setting of {bucket} never settled on {expected}");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_archive_direct_read() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Every bucket has the setting: a bucket nobody configured answers false rather than
    // refusing the way an unset logging or transfer acceleration configuration does.
    assert!(!get_enabled(&client, &bucket).await);

    put_enabled(&client, &bucket, true).await;
    wait_enabled(&client, &bucket, true).await;

    // Turning it off is a write, and it is how the setting goes back: there is no Delete for
    // it, and the read keeps answering either way.
    put_enabled(&client, &bucket, false).await;
    wait_enabled(&client, &bucket, false).await;

    delete_bucket(&client, &bucket).await;
}

/// The write carries the whole container, and the service is the one that judges it: a body
/// without the `Enabled` element is refused, and the refused write leaves the setting where it
/// was.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_archive_direct_read_rejects_a_body_without_the_flag() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    put_enabled(&client, &bucket, true).await;
    wait_enabled(&client, &bucket, true).await;

    let err = client
        .put_bucket_archive_direct_read(&PutBucketArchiveDirectReadRequest {
            bucket: Some(bucket.clone()),
            archive_direct_read_configuration: Some(ArchiveDirectReadConfiguration::default()),
            ..Default::default()
        })
        .await
        .expect_err("the service should refuse a body without the element");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "MalformedXML");
    assert_eq!(e.ec(), "0017-00000605");

    // The SDK describes the shape faithfully, so the refusal is the service's doing: the
    // setting still reads back as it was.
    assert!(get_enabled(&client, &bucket).await);

    // The request layer requires the container, so no request reaches the service.
    let err = client
        .put_bucket_archive_direct_read(&PutBucketArchiveDirectReadRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration is required");
    assert!(
        err.to_string()
            .contains("archive_direct_read_configuration"),
        "{err}"
    );

    delete_bucket(&client, &bucket).await;
}

/// The `bucketArchiveDirectRead` subresource only lands in the V1 canonicalized resource when
/// the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_archive_direct_read_with_the_v1_signature() {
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

    // An unwhitelisted subresource would come back as a signature mismatch rather than as the
    // setting, so both calls passing is what the test is about.
    put_enabled(&v1_client, &bucket, true).await;
    wait_enabled(&v1_client, &bucket, true).await;
    wait_enabled(&client, &bucket, true).await;

    delete_bucket(&client, &bucket).await;
}

/// Both operations name the bucket in the host, so a bucket that is not there is refused before
/// the setting is looked up.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_archive_direct_read_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = format!("{}-missing", unique_bucket_name(&cfg.bucket_prefix));

    let err = client
        .get_bucket_archive_direct_read(&GetBucketArchiveDirectReadRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_archive_direct_read on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");

    let err = client
        .put_bucket_archive_direct_read(&PutBucketArchiveDirectReadRequest {
            bucket: Some(bucket.clone()),
            archive_direct_read_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_archive_direct_read on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_archive_direct_read_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let bad_client = make_client(&cfg, "invalid-ak", "invalid-sk");

    create_bucket(&client, &bucket).await;

    let err = bad_client
        .get_bucket_archive_direct_read(&GetBucketArchiveDirectReadRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_archive_direct_read with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");
    assert_eq!(e.ec(), "0002-00000902");

    let err = bad_client
        .put_bucket_archive_direct_read(&PutBucketArchiveDirectReadRequest {
            bucket: Some(bucket.clone()),
            archive_direct_read_configuration: Some(configuration(Some(true))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_archive_direct_read with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The refused write left the default of a fresh bucket untouched.
    assert!(!get_enabled(&client, &bucket).await);
    delete_bucket(&client, &bucket).await;
}
