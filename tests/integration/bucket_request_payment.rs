// Integration tests for the bucket request payment operations:
// PutBucketRequestPayment and GetBucketRequestPayment, which decide who pays the
// request and traffic fees of a bucket.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    GetBucketRequestPaymentRequest, GetObjectRequest, PutBucketRequestPaymentRequest,
    PutObjectRequest, RequestPaymentConfiguration,
};
use bytes::Bytes;

async fn put_payer(client: &Client, bucket: &str, payer: &str) {
    let result = client
        .put_bucket_request_payment(&PutBucketRequestPaymentRequest {
            bucket: Some(bucket.to_string()),
            request_payment_configuration: Some(RequestPaymentConfiguration {
                payer: Some(payer.to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_bucket_request_payment failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

async fn read_payer(client: &Client, bucket: &str) -> String {
    let result = client
        .get_bucket_request_payment(&GetBucketRequestPaymentRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_request_payment failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .request_payment_configuration
        .expect("a RequestPaymentConfiguration body")
        .payer
        .expect("the Payer element")
}

/// Waits until the bucket reports `expected`, so a test never reads the setting the
/// previous PUT has not published yet.
async fn wait_payer(client: &Client, bucket: &str, expected: &str) {
    for _ in 0..20 {
        if read_payer(client, bucket).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the payer of {bucket} never became {expected}");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_request_payment() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Unlike logging or encryption, the setting always has something to report: the
    // default of a bucket that never configured it.
    assert_eq!(read_payer(&client, &bucket).await, "BucketOwner");

    put_payer(&client, &bucket, "Requester").await;
    wait_payer(&client, &bucket, "Requester").await;

    // The second write replaces the payer rather than adding to it.
    put_payer(&client, &bucket, "BucketOwner").await;
    wait_payer(&client, &bucket, "BucketOwner").await;

    delete_bucket(&client, &bucket).await;
}

/// Requests that reach a pay-by-requester bucket name the payer in the
/// `x-oss-request-payer` header. The bucket owner is exempt from that requirement, so
/// both forms succeed for the account that owns the bucket.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_request_payment_with_the_payer_header() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("requester-pays");
    let content = b"pay-by-requester payload".to_vec();

    create_bucket(&client, &bucket).await;
    put_payer(&client, &bucket, "Requester").await;
    wait_payer(&client, &bucket, "Requester").await;

    let mut put = PutObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        body: Some(RequestBody::from_bytes(Bytes::from(content.clone()))),
        ..Default::default()
    };
    put.set_header("x-oss-request-payer", "requester");
    let result = client.put_object(&put).await.expect("put_object failed");
    assert_eq!(result.status(), 200);

    let mut get = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    get.set_header("x-oss-request-payer", "requester");
    let data = client
        .get_object(&get)
        .await
        .expect("get_object with the payer header failed");
    assert_eq!(data.status(), 200);
    assert_eq!(get_data(&client, &bucket, &key).await, content);

    put_payer(&client, &bucket, "BucketOwner").await;
    wait_payer(&client, &bucket, "BucketOwner").await;

    delete_bucket(&client, &bucket).await;
}

/// The service is the one that validates the payer: the SDK serializes the value it is
/// given, and an unknown or missing one comes back as `MalformedXML`. The value is also
/// case-sensitive, which the lowercase form shows.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_request_payment_rejects_an_unknown_payer() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for payer in [Some("InvalidPayer"), Some("requester"), None] {
        let err = client
            .put_bucket_request_payment(&PutBucketRequestPaymentRequest {
                bucket: Some(bucket.clone()),
                request_payment_configuration: Some(RequestPaymentConfiguration {
                    payer: payer.map(str::to_string),
                }),
                ..Default::default()
            })
            .await
            .expect_err("the service should refuse this payer");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400);
        assert_eq!(e.error_code(), "MalformedXML");
    }

    // The refused writes left the setting alone.
    assert_eq!(read_payer(&client, &bucket).await, "BucketOwner");

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `requestPayment` subresource, which only lands in the
/// canonicalized resource when the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_request_payment_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_payer(&client, &bucket, "Requester").await;
    wait_payer(&client, &bucket, "Requester").await;

    put_payer(&client, &bucket, "BucketOwner").await;
    wait_payer(&client, &bucket, "BucketOwner").await;

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_request_payment_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_request_payment(&PutBucketRequestPaymentRequest {
            bucket: Some(bucket.clone()),
            request_payment_configuration: Some(RequestPaymentConfiguration {
                payer: Some("Requester".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect_err("the setting of a missing bucket should not be writable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_request_payment(&GetBucketRequestPaymentRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the setting of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
