// Integration tests for the extension methods: the existence checks and the file-backed
// upload and download.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::models::{DeleteObjectRequest, GetObjectRequest, PutObjectRequest};
use alibabacloud_oss_v2::{ClientError, RequestBody};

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

/// The bytes at `path`, read until two reads a millisecond apart agree.
async fn read_back(path: &std::path::Path) -> Vec<u8> {
    let mut last: Vec<u8> = Vec::new();
    for _ in 0..20 {
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        let bytes = tokio::fs::read(path).await.unwrap();
        if bytes == last {
            return bytes;
        }
        last = bytes;
    }
    last
}

/// A directory of the download cases.
fn download_dir(case: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
        .join(format!("oss_rust_sdk_get_to_file_{}", std::process::id()))
        .join(case);
    std::fs::remove_dir_all(&dir).ok();
    std::fs::create_dir_all(&dir).expect("the directory is created");
    dir
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_to_file() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("to-file");

    create_bucket(&client, &bucket).await;

    // Above the 64 KiB chunk size: the download reads the body in pieces.
    let content: Vec<u8> = (0..200 * 1024).map(|i| (i % 251) as u8).collect();
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(content.clone())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");

    let dir = download_dir("whole");
    let path = dir.join("object.bin");
    std::fs::write(&path, b"previous").expect("the local file is written");

    let mut request = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    match client.get_object_to_file(&mut request, &path).await {
        Ok(_) => {}
        Err(err) => panic!("get_object_to_file failed: {err}"),
    };

    assert_eq!(read_back(&path).await, content, "the file holds the object");

    std::fs::remove_dir_all(&dir).ok();
    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_to_file_of_an_empty_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("to-file-empty");

    create_bucket(&client, &bucket).await;
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(Vec::new())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");

    let dir = download_dir("empty");
    let path = dir.join("object.bin");

    client
        .get_object_to_file(
            &mut GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            &path,
        )
        .await
        .expect("get_object_to_file failed");

    assert_eq!(
        read_back(&path).await,
        b"",
        "an empty object lands as an empty file"
    );

    std::fs::remove_dir_all(&dir).ok();
    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_to_file_refuses_a_request_for_part_of_the_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("to-file-partial");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "the whole object stays whole").await;

    let dir = download_dir("partial");
    let path = dir.join("object.bin");

    let mut typed_range = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    typed_range.range = Some("bytes=0-3".to_string());

    let mut header_range = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    header_range.set_header("Range", "bytes=0-3");

    let mut processed = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };
    processed.process = Some("image/resize,w_100".to_string());

    for mut request in [typed_range, header_range, processed] {
        let err = match client.get_object_to_file(&mut request, &path).await {
            Ok(_) => panic!("the request states part of the object"),
            Err(err) => err,
        };
        assert_eq!(
            err.downcast_ref::<ClientError>().unwrap().code(),
            "InvalidParameter",
            "{err}"
        );
    }

    assert_eq!(
        std::fs::read_dir(&dir).unwrap().count(),
        0,
        "a refused download leaves no file"
    );

    std::fs::remove_dir_all(&dir).ok();
    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_to_file_reports_a_missing_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let dir = download_dir("absent");
    let path = dir.join("object.bin");
    std::fs::write(&path, b"previous").expect("the local file is written");

    let err = match client
        .get_object_to_file(
            &mut GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(unique_key("never-written")),
                ..Default::default()
            },
            &path,
        )
        .await
    {
        Ok(_) => panic!("the object was never written"),
        Err(err) => err,
    };

    assert_eq!(service_error(err.as_ref()).error_code(), "NoSuchKey");
    assert_eq!(
        read_back(&path).await,
        b"",
        "the file was opened for the download, and a missing object leaves it emptied"
    );

    std::fs::remove_dir_all(&dir).ok();
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_to_file_with_options() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("to-file-options");

    create_bucket(&client, &bucket).await;
    let content: Vec<u8> = (0..1024).map(|i| (i % 251) as u8).collect();
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(content.clone())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");

    let mut request = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        ..Default::default()
    };

    let dir = download_dir("options");
    let path = dir.join("object.bin");
    let options = OperationOptions::default().with_retry_max_attempts(1);
    client
        .get_object_to_file_with_options(&mut request, &path, options)
        .await
        .expect("get_object_to_file_with_options failed");
    assert_eq!(read_back(&path).await, content);

    // A download whose first request never got an answer leaves the path opened and empty.
    let gone = dir.join("given-up.bin");
    std::fs::write(&gone, b"previous").expect("the local file is written");
    let options = OperationOptions::default().with_timeout(std::time::Duration::from_millis(1));
    let err = match client
        .get_object_to_file_with_options(&mut request, &gone, options)
        .await
    {
        Ok(_) => panic!("the download was given one millisecond"),
        Err(err) => err,
    };
    assert!(
        err.to_string().contains("operation timed out"),
        "the deadline is what ended the download: {err}"
    );
    assert_eq!(read_back(&gone).await, b"");
    assert_eq!(
        read_back(&path).await,
        content,
        "the first download still holds the object"
    );

    std::fs::remove_dir_all(&dir).ok();
    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}
