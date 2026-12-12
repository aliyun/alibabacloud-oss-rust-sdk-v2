// Integration tests for AppendObject and SealAppendObject.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    AppendObjectRequest, AppendObjectResult, DeleteObjectRequest, HeadObjectRequest,
    SealAppendObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::utils::calc_crc64;

/// Appends `content` at `position`, continuing the CRC64 check from `init_crc`.
async fn append_text(
    client: &Client,
    bucket: &str,
    key: &str,
    position: i64,
    init_crc: Option<u64>,
    content: &str,
) -> AppendObjectResult {
    let result = client
        .append_object(&AppendObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            position: Some(position),
            body: Some(RequestBody::from_string(content.to_string())),
            init_hash_crc64: init_crc,
            ..Default::default()
        })
        .await
        .expect("append_object failed");
    assert_eq!(result.status(), 200);

    result
}

#[tokio::test]
#[serial_test::serial]
async fn test_append_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append");

    create_bucket(&client, &bucket).await;

    // The first append of an object writes at 0 and counts the CRC64 from
    // nothing, which is what the service reports for the object so far.
    let first = append_text(&client, &bucket, &key, 0, Some(0), "hello ").await;
    assert_eq!(first.next_position(), 6);
    assert_eq!(first.hash_crc64_as_u64(), calc_crc64(0, b"hello "));

    // The following append continues from both reported values, so the check
    // covers the whole object rather than only the appended bytes.
    let second = append_text(
        &client,
        &bucket,
        &key,
        first.next_position(),
        Some(first.hash_crc64_as_u64()),
        "world",
    )
    .await;
    assert_eq!(second.next_position(), 11);
    assert_eq!(second.hash_crc64_as_u64(), calc_crc64(0, b"hello world"));

    assert_eq!(get_data(&client, &bucket, &key).await, b"hello world");

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

/// An append that does not start where the object ends is rejected, which is how a
/// lost position shows up.
#[tokio::test]
#[serial_test::serial]
async fn test_append_object_wrong_position() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-position");

    create_bucket(&client, &bucket).await;
    append_text(&client, &bucket, &key, 0, Some(0), "hello ").await;

    let err = client
        .append_object(&AppendObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            position: Some(11),
            body: Some(RequestBody::from_string("world".to_string())),
            ..Default::default()
        })
        .await
        .expect_err("append at a stale position should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 409);
    assert_eq!(e.error_code(), "PositionNotEqualToLength");

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

/// The Content-Type of an append is taken from the object name, so the appended
/// object is typed without the caller stating it.
#[tokio::test]
#[serial_test::serial]
async fn test_append_object_detects_the_content_type() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-mime");

    create_bucket(&client, &bucket).await;
    append_text(&client, &bucket, &key, 0, None, "hello ").await;

    let result = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(result.content_type(), "text/plain");

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_seal_append_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("seal");

    create_bucket(&client, &bucket).await;

    let content = "x".repeat(100);
    let append = append_text(&client, &bucket, &key, 0, Some(0), &content).await;
    assert_eq!(append.next_position(), content.len() as i64);

    // Some regions and accounts do not support sealing an appendable object, and
    // answer 400 OperationNotSupported; the rest of the assertions then do not
    // apply.
    match client
        .seal_append_object(&SealAppendObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            position: Some(append.next_position()),
            ..Default::default()
        })
        .await
    {
        Ok(sealed) => {
            assert_eq!(sealed.status(), 200);
            assert!(!sealed.sealed_time().is_empty());

            // The object keeps the content it had when it was sealed.
            assert_eq!(get_data(&client, &bucket, &key).await, content.as_bytes());

            // Sealing again at a position the object does not have fails.
            let err = client
                .seal_append_object(&SealAppendObjectRequest {
                    bucket: Some(bucket.clone()),
                    key: Some(key.clone()),
                    position: Some(0),
                    ..Default::default()
                })
                .await
                .expect_err("seal at a stale position should fail");
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 409);
            assert_eq!(e.error_code(), "PositionNotEqualToLength");
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 400);
            assert_eq!(e.error_code(), "OperationNotSupported");
        }
    }

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

/// An append is refused before the service sees the content when the credentials
/// do not resolve.
#[tokio::test]
#[serial_test::serial]
async fn test_append_object_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .append_object(&AppendObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            position: Some(0),
            body: Some(RequestBody::from_string("hello".to_string())),
            ..Default::default()
        })
        .await
        .expect_err("append with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}

/// The V1 canonicalized resource is assembled from the query parameters the
/// request carries, so a V1-signed append and seal cover `append`, `position`
/// and `seal` against the service. The signature is validated before sealing is
/// refused, so an account without seal support answers 400 rather than 403 and
/// the signing is still covered.
#[tokio::test]
#[serial_test::serial]
async fn test_append_object_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-v1");

    create_bucket(&client, &bucket).await;

    let first = append_text(&client, &bucket, &key, 0, Some(0), "hello ").await;
    let second = append_text(
        &client,
        &bucket,
        &key,
        first.next_position(),
        Some(first.hash_crc64_as_u64()),
        "world",
    )
    .await;
    assert_eq!(second.next_position(), 11);
    assert_eq!(get_data(&client, &bucket, &key).await, b"hello world");

    match client
        .seal_append_object(&SealAppendObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            position: Some(second.next_position()),
            ..Default::default()
        })
        .await
    {
        Ok(sealed) => assert_eq!(sealed.status(), 200),
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(
                e.error_code(),
                "OperationNotSupported",
                "a V1-signed seal must pass the signature check: {e}"
            );
        }
    }

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}
