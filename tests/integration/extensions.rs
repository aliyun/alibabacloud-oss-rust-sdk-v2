// Integration tests for the extension methods: is_object_exist, is_bucket_exist.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::models::{DeleteObjectRequest, PutObjectRequest};

#[tokio::test]
#[serial_test::serial]
async fn test_is_object_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("exist");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "existence check").await;

    assert!(
        client
            .is_object_exist(&bucket, &key)
            .await
            .expect("is_object_exist failed"),
        "the object that was just uploaded should exist"
    );

    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");

    assert!(
        !client
            .is_object_exist(&bucket, &key)
            .await
            .expect("is_object_exist failed"),
        "a deleted object does not exist"
    );

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_is_object_exist_never_created() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    assert!(
        !client
            .is_object_exist(&bucket, "no-such-key.txt")
            .await
            .expect("is_object_exist failed"),
        "a key that was never written does not exist"
    );

    // A bucket that is not there says nothing about its objects, so the service error
    // is handed back instead of an answer.
    delete_bucket(&client, &bucket).await;

    let err = client
        .is_object_exist(&bucket, "no-such-key.txt")
        .await
        .expect_err("checking an object of a missing bucket should fail");
    assert_eq!(service_error(err.as_ref()).error_code(), "NoSuchBucket");
}

#[tokio::test]
#[serial_test::serial]
async fn test_is_object_exist_with_options() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("exist-opts");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "options").await;

    let options = OperationOptions::default().with_retry_max_attempts(1);
    assert!(
        client
            .is_object_exist_with_options(&bucket, &key, options)
            .await
            .expect("is_object_exist_with_options failed")
    );

    // A budget of zero attempts still sends the request.
    let options = OperationOptions::default().with_retry_max_attempts(0);
    assert!(
        client
            .is_object_exist_with_options(&bucket, &key, options)
            .await
            .expect("is_object_exist_with_options failed")
    );

    // One attempt is enough to read a missing object.
    client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");

    let options = OperationOptions::default().with_retry_max_attempts(0);
    assert!(
        !client
            .is_object_exist_with_options(&bucket, &key, options)
            .await
            .expect("is_object_exist_with_options failed")
    );

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_is_bucket_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    assert!(
        !client
            .is_bucket_exist(&bucket)
            .await
            .expect("is_bucket_exist failed"),
        "a bucket name that was never created does not exist"
    );

    create_bucket(&client, &bucket).await;

    assert!(
        client
            .is_bucket_exist(&bucket)
            .await
            .expect("is_bucket_exist failed"),
        "the bucket that was just created should exist"
    );

    delete_bucket(&client, &bucket).await;

    assert!(
        !client
            .is_bucket_exist(&bucket)
            .await
            .expect("is_bucket_exist failed"),
        "a deleted bucket does not exist"
    );
}

#[tokio::test]
#[serial_test::serial]
async fn test_is_bucket_exist_with_options() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let options = OperationOptions::default().with_retry_max_attempts(1);
    assert!(
        client
            .is_bucket_exist_with_options(&bucket, options)
            .await
            .expect("is_bucket_exist_with_options failed")
    );

    let options = OperationOptions::default().with_retry_max_attempts(0);
    assert!(
        client
            .is_bucket_exist_with_options(&bucket, options)
            .await
            .expect("is_bucket_exist_with_options failed")
    );

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_exist_with_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");

    // A refusal says nothing about the object, so the error is handed back rather than
    // read as absence.
    let err = bad_client
        .is_object_exist(&bucket, "key")
        .await
        .expect_err("an unauthorized check should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    // The bucket did answer, which is all the check needs to call it existing.
    assert!(
        bad_client
            .is_bucket_exist(&bucket)
            .await
            .expect("is_bucket_exist failed"),
        "an unreadable bucket still exists"
    );

    delete_bucket(&good_client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_from_file() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("from-file");

    create_bucket(&client, &bucket).await;

    // Above the 64 KiB chunk size: the upload reads the file in pieces.
    let content: Vec<u8> = (0..200 * 1024).map(|i| (i % 251) as u8).collect();
    let path = std::env::temp_dir().join(format!(
        "oss_rust_sdk_put_from_file_{}.bin",
        std::process::id()
    ));
    std::fs::write(&path, &content).expect("the local file is written");

    let mut request = PutObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    let result = match client.put_object_from_file(&mut request, &path).await {
        Ok(result) => result,
        Err(err) => panic!("put_object_from_file failed: {err}"),
    };
    assert_eq!(result.status(), 200);
    assert!(!result.etag().is_empty(), "the service stated an etag");
    assert!(
        request.body.is_none(),
        "the body the call set is cleared on the way out"
    );
    assert_eq!(
        get_data(&client, &bucket, &key).await,
        content,
        "the object holds the bytes of the file"
    );

    std::fs::remove_file(&path).ok();
    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_from_file_with_a_missing_path() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("absent");

    create_bucket(&client, &bucket).await;

    let mut request = PutObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    let err = match client
        .put_object_from_file(&mut request, "/tmp/oss-rust-sdk-absent-xyz.bin")
        .await
    {
        Ok(_) => panic!("the file is not there"),
        Err(err) => err,
    };

    // The size of the body is taken before the request is built: the answer of the
    // operating system arrives unwrapped and no request was spent on it.
    let io_error = err
        .downcast_ref::<std::io::Error>()
        .expect("the failure is the answer of the operating system");
    assert_eq!(io_error.kind(), std::io::ErrorKind::NotFound);
    assert!(request.body.is_none(), "the request stays reusable");
    assert!(
        !client
            .is_object_exist(&bucket, &key)
            .await
            .expect("is_object_exist failed"),
        "a body that never arrived leaves no object behind"
    );

    delete_bucket(&client, &bucket).await;
}
