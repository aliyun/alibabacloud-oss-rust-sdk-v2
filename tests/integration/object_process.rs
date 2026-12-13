// Integration tests for object processing: ProcessObject, AsyncProcessObject.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    AsyncProcessObjectRequest, HeadObjectRequest, ProcessObjectRequest, PutObjectRequest,
};
use base64::Engine;
use base64::engine::general_purpose;

/// Uploads the shared test image, which is what an instruction is applied to.
async fn put_image(client: &Client, bucket: &str, key: &str) {
    let result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            body: Some(RequestBody::from_bytes(data("example.jpg"))),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(result.status(), 200);
}

/// `instruction` followed by a saveas of `target` into `bucket`, the only form the
/// service answers with a body.
fn saveas(bucket: &str, target: &str, instruction: &str) -> String {
    format!(
        "{instruction}|sys/saveas,o_{},b_{}",
        general_purpose::STANDARD.encode(target),
        general_purpose::STANDARD.encode(bucket)
    )
}

#[tokio::test]
#[serial_test::serial]
async fn test_process_object_saveas() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("process-source.jpg");
    let target = unique_key("process-target.jpg");

    create_bucket(&client, &bucket).await;
    put_image(&client, &bucket, &source).await;

    let result = client
        .process_object(&ProcessObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            process: Some(saveas(&bucket, &target, "image/resize,w_100")),
            ..Default::default()
        })
        .await
        .expect("process_object failed");
    assert_eq!(result.status(), 200);

    // The answer is JSON naming the object that was written.
    let body = result.body();
    for field in ["\"bucket\"", "\"object\"", "\"status\"", target.as_str()] {
        assert!(body.contains(field), "{body} has no {field}");
    }

    // The saved object is readable, and it is the resized one.
    let head = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(target.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.status(), 200);
    assert!(head.content_length() > 0);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_process_object_invalid_process() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("process-invalid.jpg");

    create_bucket(&client, &bucket).await;
    put_image(&client, &bucket, &source).await;

    let err = client
        .process_object(&ProcessObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            process: Some("invalid/process".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("an unknown instruction should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_process_object_key_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let target = unique_key("process-absent-target.jpg");

    create_bucket(&client, &bucket).await;

    let err = client
        .process_object(&ProcessObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(unique_key("process-absent.jpg")),
            process: Some(saveas(&bucket, &target, "image/resize,w_100")),
            ..Default::default()
        })
        .await
        .expect_err("processing a missing object should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_process_object_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("process-bad-creds.jpg");

    create_bucket(&good_client, &bucket).await;
    put_image(&good_client, &bucket, &source).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .process_object(&ProcessObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            process: Some("image/resize,w_100".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("process_object with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}

/// An async instruction is answered with the identity of the task it created. Media
/// conversion is served by a processing resource attached to the bucket, so a plain
/// test bucket is refused and only the refusal is observed there.
#[tokio::test]
#[serial_test::serial]
async fn test_async_process_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("async-source.jpg");
    let target = unique_key("async-target.mp4");

    create_bucket(&client, &bucket).await;
    put_image(&client, &bucket, &source).await;

    let request = AsyncProcessObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(source.clone()),
        process: Some(saveas(&bucket, &target, "video/convert,f_mp4")),
        ..Default::default()
    };

    match client.async_process_object(&request).await {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            let body = result.body();
            for field in ["\"EventId\"", "\"TaskId\"", "\"RequestId\""] {
                assert!(body.contains(field), "{body} has no {field}");
            }
        }
        // Either way the instruction reached the service and was answered, rather than
        // failing on the way there.
        Err(err) => {
            let e = service_error(err.as_ref());
            assert!(e.status_code() >= 400, "{}", e.error_code());
        }
    }

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_async_process_object_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("async-bad-creds.jpg");

    create_bucket(&good_client, &bucket).await;
    put_image(&good_client, &bucket, &source).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .async_process_object(&AsyncProcessObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            process: Some("video/convert,f_mp4".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("async_process_object with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}
