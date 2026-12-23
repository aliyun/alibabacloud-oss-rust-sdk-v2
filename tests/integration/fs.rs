// Integration tests for the seekable object reader: opening an object, moving
// the cursor, prefetched reads, and the version an open selects.

use std::io::{ErrorKind, SeekFrom};
use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::fs::OpenOptions;
use alibabacloud_oss_v2::models::{
    GetBucketVersioningRequest, PutBucketVersioningRequest, PutObjectRequest,
    VersioningConfiguration,
};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

/// Deterministic bytes of a `len`-long object.
fn content_of(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

async fn put_bytes(client: &Client, bucket: &str, key: &str, content: &[u8]) -> String {
    let result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            body: Some(RequestBody::from_bytes(content.to_vec())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(result.status(), 200);
    result.etag().to_string()
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_object_reads_the_whole_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("open-read");

    create_bucket(&client, &bucket).await;

    let content = content_of(200 * 1024);
    let etag = put_bytes(&client, &bucket, &key, &content).await;

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    assert_eq!(
        file.metadata().content_length(),
        Some(content.len() as u64),
        "the length comes from the HEAD that opened the file"
    );
    assert_eq!(file.metadata().etag(), Some(etag.as_str()));
    assert!(file.metadata().version_id().is_none());

    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, content, "the file hands out the whole object");
    assert_eq!(file.stream_position().await.unwrap(), content.len() as u64);

    let mut spare = [0u8; 16];
    assert_eq!(
        file.read(&mut spare).await.unwrap(),
        0,
        "reading past the end answers nothing"
    );

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_object_seeks_and_reads_a_tail() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("open-seek");

    create_bucket(&client, &bucket).await;

    let content = content_of(120 * 1024);
    let len = content.len() as u64;
    put_bytes(&client, &bucket, &key, &content).await;

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");

    assert_eq!(
        file.seek(SeekFrom::Start(64 * 1024)).await.unwrap(),
        64 * 1024
    );
    let mut window = vec![0u8; 8 * 1024];
    file.read_exact(&mut window)
        .await
        .expect("read_exact failed");
    assert_eq!(
        window,
        content[64 * 1024..72 * 1024],
        "a read after a seek starts where the cursor stands"
    );

    assert_eq!(file.seek(SeekFrom::End(-1024)).await.unwrap(), len - 1024);
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.expect("read failed");
    assert_eq!(
        tail,
        content[content.len() - 1024..],
        "the tail of the object"
    );

    assert_eq!(file.seek(SeekFrom::End(8)).await.unwrap(), len + 8);
    assert_eq!(file.read(&mut window[..1]).await.unwrap(), 0);

    assert_eq!(
        file.seek(SeekFrom::Current(-((len as i64) + 9)))
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidInput
    );
    assert_eq!(file.stream_position().await.unwrap(), len + 8);

    file.seek(SeekFrom::Start(100 * 1024)).await.unwrap();
    let mut copied = Vec::new();
    assert_eq!(
        tokio::io::copy(&mut file, &mut copied).await.unwrap(),
        len - 100 * 1024
    );
    assert_eq!(copied, content[100 * 1024..], "copy walks to the end");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_object_with_prefetch() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("open-prefetch");

    create_bucket(&client, &bucket).await;

    let content = content_of(300 * 1024);
    put_bytes(&client, &bucket, &key, &content).await;

    let options = OpenOptions::default()
        .enable_prefetch(true)
        .chunk_size(64 * 1024)
        .prefetch_num(3)
        .prefetch_threshold(0);
    let mut file = client
        .open_object_with_options(&bucket, &key, &options)
        .await
        .expect("open_object_with_options failed");

    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(
        bytes, content,
        "prefetched ranges arrive in order and complete"
    );

    // One seek stays under the out-of-order threshold, and the window opens again.
    file.seek(SeekFrom::Start(150 * 1024)).await.unwrap();
    let mut again = Vec::new();
    file.read_to_end(&mut again).await.expect("read failed");
    assert_eq!(
        again,
        content[150 * 1024..],
        "a seek back reads the tail again"
    );

    file.seek(SeekFrom::Start(200 * 1024)).await.unwrap();
    let mut rest = Vec::new();
    file.read_to_end(&mut rest).await.expect("read failed");
    assert_eq!(rest, content[200 * 1024..]);

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_object_reports_a_missing_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .open_object(&bucket, "no-such-key.bin")
        .await
        .expect_err("opening a key that was never written should fail");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);
    assert!(
        err.downcast_ref::<std::io::Error>().is_none(),
        "the HEAD failure comes back as the service error, not as an I/O error"
    );

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_object_of_an_empty_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("open-empty");

    create_bucket(&client, &bucket).await;
    put_bytes(&client, &bucket, &key, b"").await;

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    assert_eq!(file.metadata().content_length(), Some(0));
    assert_eq!(file.read(&mut [0u8; 8]).await.unwrap(), 0);
    assert_eq!(file.seek(SeekFrom::End(0)).await.unwrap(), 0);

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_object_of_an_other_version() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("open-version");

    create_bucket(&client, &bucket).await;
    client
        .put_bucket_versioning(&PutBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some("Enabled".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_bucket_versioning failed");

    // An object stored before the change is readable has no version to name.
    let mut state = String::new();
    for _ in 0..20 {
        let result = client
            .get_bucket_versioning(&GetBucketVersioningRequest {
                bucket: Some(bucket.clone()),
                ..Default::default()
            })
            .await
            .expect("get_bucket_versioning failed");
        state = result.versioning_status().to_string();
        if state == "Enabled" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    assert_eq!(state, "Enabled", "versioning never became readable");

    let first = content_of(40 * 1024);
    let second = content_of(60 * 1024);
    let put = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(first.clone())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    let first_version = put.version_id().to_string();
    assert!(!first_version.is_empty());
    put_bytes(&client, &bucket, &key, &second).await;

    let options = OpenOptions::default().version_id(&first_version);
    let mut file = client
        .open_object_with_options(&bucket, &key, &options)
        .await
        .expect("open_object_with_options failed");
    assert_eq!(file.metadata().version_id(), Some(first_version.as_str()));
    assert_eq!(file.metadata().content_length(), Some(first.len() as u64));

    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, first, "the opened version keeps its own bytes");

    // The same version is what a resumed read asks for, and its length is the
    // length of that version rather than of the current one.
    file.seek(SeekFrom::Start(30 * 1024)).await.unwrap();
    let mut tail = Vec::new();
    file.read_to_end(&mut tail).await.expect("read failed");
    assert_eq!(tail, first[30 * 1024..]);

    // Without a version the current object answers.
    let mut current = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    assert_eq!(
        current.metadata().content_length(),
        Some(second.len() as u64)
    );
    let mut bytes = Vec::new();
    current
        .read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, second);

    delete_bucket(&client, &bucket).await;
}
