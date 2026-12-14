// Integration tests for the bucket access monitor operations: PutBucketAccessMonitor and
// GetBucketAccessMonitor, which manage whether a bucket records the last access time of its
// objects.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    AccessMonitorConfiguration, GetBucketAccessMonitorRequest, GetBucketInfoRequest,
    PutBucketAccessMonitorRequest,
};

fn configuration(status: Option<&str>) -> AccessMonitorConfiguration {
    AccessMonitorConfiguration {
        status: status.map(str::to_string),
    }
}

/// Writes the tracking status, which is the only state the container carries.
async fn put_status(client: &Client, bucket: &str, status: &str) {
    let result = client
        .put_bucket_access_monitor(&PutBucketAccessMonitorRequest {
            bucket: Some(bucket.to_string()),
            access_monitor_configuration: Some(configuration(Some(status))),
            ..Default::default()
        })
        .await
        .expect("put_bucket_access_monitor failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the status of `bucket`, which the bucket always has: the setting is not a
/// configuration somebody switches on but a state every bucket carries.
async fn get_status(client: &Client, bucket: &str) -> String {
    let result = client
        .get_bucket_access_monitor(&GetBucketAccessMonitorRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_access_monitor failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .access_monitor_configuration
        .expect("an AccessMonitorConfiguration body")
        .status
        .expect("the Status element")
}

/// Waits until the bucket reports `expected`, so a test never reads a setting the previous
/// PUT has not published yet.
async fn wait_status(client: &Client, bucket: &str, expected: &str) {
    for _ in 0..20 {
        if get_status(client, bucket).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the access monitor of {bucket} never settled on {expected}");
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
            .access_monitor
            .expect("the AccessMonitor element");
        if flag == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the access monitor of {bucket} never settled in GetBucketInfo");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_access_monitor() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket nobody configured reports the state it was created with, and the body is
    // only the status: the copy-related element some siblings model is not on the wire.
    assert_eq!(get_status(&client, &bucket).await, "Disabled");
    wait_info_flag(&client, &bucket, "Disabled").await;

    put_status(&client, &bucket, "Enabled").await;
    wait_status(&client, &bucket, "Enabled").await;
    wait_info_flag(&client, &bucket, "Enabled").await;

    // Turning tracking back off is a write: there is no Delete for it, and the read keeps
    // answering either way.
    put_status(&client, &bucket, "Disabled").await;
    wait_status(&client, &bucket, "Disabled").await;
    wait_info_flag(&client, &bucket, "Disabled").await;

    delete_bucket(&client, &bucket).await;
}

/// The write carries the whole container, and the service is the one that judges it. Both a
/// container without the element and a status outside the two documented spellings are
/// refused, and a refused write leaves the setting where it was.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_access_monitor_rejects_an_unusable_status() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    put_status(&client, &bucket, "Enabled").await;
    wait_status(&client, &bucket, "Enabled").await;

    // A container that leaves the element out, and one whose value the service does not
    // know — the comparison is case-sensitive, so a lowercase `enabled` is not a status.
    for (body, ec) in [
        (AccessMonitorConfiguration::default(), "0036-00000002"),
        (configuration(Some("enabled")), "0036-00000004"),
    ] {
        let err = client
            .put_bucket_access_monitor(&PutBucketAccessMonitorRequest {
                bucket: Some(bucket.clone()),
                access_monitor_configuration: Some(body),
                ..Default::default()
            })
            .await
            .expect_err("the service should refuse an unusable status");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400);
        assert_eq!(e.error_code(), "MalformedXML");
        assert_eq!(e.ec(), ec);
    }

    // The SDK describes the shape faithfully, so the refusals are the service's doing: the
    // setting still reads back as it was.
    assert_eq!(get_status(&client, &bucket).await, "Enabled");

    // The request layer requires the container, so no request reaches the service.
    let err = client
        .put_bucket_access_monitor(&PutBucketAccessMonitorRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration is required");
    assert!(
        err.to_string().contains("access_monitor_configuration"),
        "{err}"
    );

    delete_bucket(&client, &bucket).await;
}

/// Unlike the other bucket settings, `accessmonitor` is not part of the V1 canonicalized
/// resource — the family leaves it out of the signed subresources — and the service accepts
/// the signature that way, so both calls pass without a whitelist entry.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_access_monitor_with_the_v1_signature() {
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

    put_status(&v1_client, &bucket, "Enabled").await;
    wait_status(&v1_client, &bucket, "Enabled").await;
    wait_status(&client, &bucket, "Enabled").await;

    delete_bucket(&client, &bucket).await;
}

/// Both operations name the bucket in the host, so a bucket that is not there is refused
/// before the setting is looked up.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_access_monitor_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = format!("{}-missing", unique_bucket_name(&cfg.bucket_prefix));

    let err = client
        .get_bucket_access_monitor(&GetBucketAccessMonitorRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_access_monitor on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");

    let err = client
        .put_bucket_access_monitor(&PutBucketAccessMonitorRequest {
            bucket: Some(bucket.clone()),
            access_monitor_configuration: Some(configuration(Some("Enabled"))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_access_monitor on a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_access_monitor_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let bad_client = make_client(&cfg, "invalid-ak", "invalid-sk");

    create_bucket(&client, &bucket).await;

    let err = bad_client
        .get_bucket_access_monitor(&GetBucketAccessMonitorRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_access_monitor with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    let err = bad_client
        .put_bucket_access_monitor(&PutBucketAccessMonitorRequest {
            bucket: Some(bucket.clone()),
            access_monitor_configuration: Some(configuration(Some("Enabled"))),
            ..Default::default()
        })
        .await
        .expect_err("put_bucket_access_monitor with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The refused write left tracking off.
    assert_eq!(get_status(&client, &bucket).await, "Disabled");
    delete_bucket(&client, &bucket).await;
}
