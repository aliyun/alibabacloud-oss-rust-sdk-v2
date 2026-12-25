// Integration tests for the seekable object reader: opening an object, moving
// the cursor, prefetched reads, and the version an open selects. Also for the
// sequential writers: multipart publishing, checkpoint recovery, and append visibility.

use std::error::Error as _;
use std::io::{ErrorKind, SeekFrom};
use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::fs::{AppendOptions, CreateOptions, OpenOptions, WriteCheckpoint};
use alibabacloud_oss_v2::models::{
    AppendObjectRequest, GetBucketVersioningRequest, GetObjectTaggingRequest, HeadObjectRequest,
    PutBucketVersioningRequest, PutObjectRequest, SealAppendObjectRequest, VersioningConfiguration,
};
use alibabacloud_oss_v2::utils::calc_crc64;
use alibabacloud_oss_v2::{ByteStream, RequestBody, ServiceError};
use bytes::Bytes;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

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
async fn test_open_appendable_object_writes_directly_and_reopens() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-file");
    create_bucket(&client, &bucket).await;

    let mut file = client.open_appendable_object(&bucket, &key).await.unwrap();
    assert_eq!(file.position(), 0);
    file.write_all(b"first").await.unwrap();
    file.flush().await.unwrap();
    assert_eq!(file.position(), 5);

    let mut reader = client.open_object(&bucket, &key).await.unwrap();
    let mut data = Vec::new();
    reader.read_to_end(&mut data).await.unwrap();
    assert_eq!(data, b"first");
    drop(file);

    let mut file = client.open_appendable_object(&bucket, &key).await.unwrap();
    assert_eq!(file.position(), 5);
    assert_eq!(
        tokio::io::copy(&mut &b" second"[..], &mut file)
            .await
            .unwrap(),
        7
    );
    file.shutdown().await.unwrap();
    assert_eq!(file.position(), 12);

    let mut reader = client.open_object(&bucket, &key).await.unwrap();
    data.clear();
    reader.read_to_end(&mut data).await.unwrap();
    assert_eq!(data, b"first second");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_appendable_object_direct_write_stream() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-stream");
    create_bucket(&client, &bucket).await;

    let options = AppendOptions::default().direct(true);
    let mut file = client
        .open_appendable_object_with_options(&bucket, &key, &options)
        .await
        .expect("open_appendable_object failed");
    assert_eq!(file.position(), 0);

    let batches: [[&[u8]; 2]; 2] = [[b"first ", b"stream"], [b" then ", b"second"]];
    let mut position = 0;
    for chunks in batches {
        let len: usize = chunks.iter().map(|chunk| chunk.len()).sum();
        let stream = futures_util::stream::iter(
            chunks
                .into_iter()
                .map(|chunk| Ok(Bytes::from_static(chunk))),
        );
        let body = RequestBody::from_stream(ByteStream::new(stream), Some(len as u64));
        assert_eq!(
            file.write_stream(body).await.expect("write_stream failed"),
            len
        );
        position += len as u64;
        assert_eq!(file.position(), position);
    }

    let expected = b"first stream then second";
    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.next_append_position(), Some(expected.len() as i64));
    assert_eq!(head.content_length(), expected.len() as i64);
    assert_eq!(head.hash_crc64(), calc_crc64(0, expected).to_string());
    assert_eq!(get_data(&client, &bucket, &key).await, expected);

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_appendable_object_direct_stream_without_length() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-lengthless");
    create_bucket(&client, &bucket).await;

    let options = AppendOptions::default().direct(true);
    let mut file = client
        .open_appendable_object_with_options(&bucket, &key, &options)
        .await
        .expect("open_appendable_object failed");

    let chunks: Vec<Result<Bytes, Box<dyn std::error::Error + Send + Sync>>> = vec![
        Ok(Bytes::from_static(b"hello ")),
        Ok(Bytes::from_static(b"world")),
    ];
    let stream = ByteStream::new(futures_util::stream::iter(chunks));
    let body = RequestBody::from_stream(stream, None);
    assert_eq!(file.write_stream(body).await.unwrap(), 11);
    assert_eq!(file.position(), 11);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), 11);
    assert_eq!(head.next_append_position(), Some(11));
    assert_eq!(head.hash_crc64(), calc_crc64(0, b"hello world").to_string());
    assert_eq!(get_data(&client, &bucket, &key).await, b"hello world");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_appendable_object_applies_create_parameter_once() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-attrs");
    create_bucket(&client, &bucket).await;

    let mut metadata = std::collections::HashMap::new();
    metadata.insert("source".to_string(), "fs-test".to_string());
    let options = AppendOptions::default().direct(true).create_parameter(
        AppendObjectRequest::default()
            .with_content_type("text/plain")
            .with_cache_control("no-cache")
            .with_tagging("team=storage")
            .with_metadata(metadata),
    );
    let mut file = client
        .open_appendable_object_with_options(&bucket, &key, &options)
        .await
        .expect("open_appendable_object failed");
    assert_eq!(file.metadata().content_length(), None);
    assert_eq!(file.write_bytes(b"hello ").await.unwrap(), 6);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.object_type(), "Appendable");
    assert_eq!(head.content_type(), "text/plain");
    assert_eq!(head.headers().get("Cache-Control"), Some("no-cache"));
    assert_eq!(head.headers().get("x-oss-meta-source"), Some("fs-test"));
    assert_eq!(head.tagging_count(), 1);

    // The attributes belong to the append that created the object, and a later session leaves them
    // alone.
    let mut reopened = client
        .open_appendable_object(&bucket, &key)
        .await
        .expect("reopening failed");
    assert_eq!(reopened.position(), 6);
    reopened.write_bytes(b"world").await.unwrap();
    reopened.shutdown().await.unwrap();
    assert_eq!(reopened.position(), 11);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_type(), "text/plain");
    assert_eq!(head.headers().get("x-oss-meta-source"), Some("fs-test"));
    assert_eq!(head.next_append_position(), Some(11));
    assert_eq!(head.hash_crc64(), calc_crc64(0, b"hello world").to_string());
    assert_eq!(get_data(&client, &bucket, &key).await, b"hello world");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_appendable_object_rejects_a_normal_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-normal");
    create_bucket(&client, &bucket).await;

    put_bytes(&client, &bucket, &key, b"normal object").await;

    let err = client
        .open_appendable_object(&bucket, &key)
        .await
        .expect_err("a Normal object is not an append target");
    assert_eq!(
        err.downcast::<std::io::Error>().unwrap().kind(),
        ErrorKind::Unsupported
    );

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_appendable_object_continues_an_object_from_the_append_api() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-api");
    create_bucket(&client, &bucket).await;

    let first = client
        .append_object(&AppendObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            position: Some(0),
            body: Some(RequestBody::from_string("hello ")),
            init_hash_crc64: Some(0),
            ..Default::default()
        })
        .await
        .expect("append_object failed");
    assert_eq!(first.next_position(), 6);

    // Opening takes both the position and the CRC64 from HEAD, so the handle continues the object
    // the raw operation started.
    let mut file = client
        .open_appendable_object(&bucket, &key)
        .await
        .expect("open_appendable_object failed");
    assert_eq!(file.position(), 6);
    assert_eq!(file.metadata().content_length(), Some(6));
    file.write_bytes(b"world").await.unwrap();
    file.shutdown().await.unwrap();
    assert_eq!(file.position(), 11);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), 11);
    assert_eq!(head.hash_crc64(), calc_crc64(0, b"hello world").to_string());
    assert_eq!(get_data(&client, &bucket, &key).await, b"hello world");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_appendable_object_rejects_a_sealed_object_write() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("append-sealed");
    create_bucket(&client, &bucket).await;

    let options = AppendOptions::default().direct(true);
    let mut file = client
        .open_appendable_object_with_options(&bucket, &key, &options)
        .await
        .expect("open_appendable_object failed");
    file.write_bytes(b"hello").await.unwrap();
    assert_eq!(file.position(), 5);

    let sealed = client
        .seal_append_object(
            &SealAppendObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key)
                .with_position(5),
        )
        .await;
    if let Err(err) = &sealed {
        // SealAppendObject is switched off for some accounts and regions.
        if err
            .downcast_ref::<ServiceError>()
            .is_some_and(|err| err.error_code() == "OperationNotSupported")
        {
            eprintln!("skipping: seal is not supported here");
            remove_object(&client, &bucket, &key).await;
            delete_bucket(&client, &bucket).await;
            return;
        }
    }
    sealed.expect("seal_append_object failed");

    // HEAD still reports an Appendable object, and the sealed length is what the handle starts at.
    let mut reopened = client
        .open_appendable_object(&bucket, &key)
        .await
        .expect("reopening a sealed object failed");
    assert_eq!(reopened.position(), 5);
    let err = reopened
        .write_bytes(b"more")
        .await
        .expect_err("a sealed object rejects appends");
    let service = err
        .get_ref()
        .and_then(|source| source.downcast_ref::<ServiceError>());
    assert!(
        service.is_some_and(|service| service.status_code() == 409),
        "expected a 409 append rejection, got {err:?}"
    );
    assert_eq!(reopened.position(), 5);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), 5);
    assert_eq!(get_data(&client, &bucket, &key).await, b"hello");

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

#[tokio::test]
#[serial_test::serial]
async fn test_create_writable_object_publishes_a_small_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-small");

    create_bucket(&client, &bucket).await;

    let content = content_of(2048);
    let mut file = client
        .create_writable_object(&bucket, &key)
        .expect("create_writable_object failed");
    for chunk in content.chunks(512) {
        file.write_all(chunk).await.expect("write_all failed");
    }
    assert_eq!(file.position(), content.len() as u64);
    assert!(
        file.checkpoint().is_none(),
        "no part was filled, and the writer has taken no upload ID"
    );
    file.shutdown().await.expect("shutdown failed");
    file.shutdown().await.expect("shutdown is idempotent");

    let err = file
        .write_all(b"more")
        .await
        .expect_err("writing to a closed writer fails");
    assert_eq!(err.kind(), ErrorKind::BrokenPipe);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), content.len() as i64);

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(
        bytes, content,
        "the closed writer published the whole input"
    );

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_create_writable_object_uploads_parts_and_records_a_checkpoint() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-parts");
    let part_size = 100 * 1024;

    create_bucket(&client, &bucket).await;

    let content = content_of(2 * part_size + part_size / 2);
    let options = CreateOptions::default()
        .part_size(part_size)
        .parallel_num(2);
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    file.write_all(&content).await.expect("write_all failed");
    file.flush().await.expect("flush failed");

    let checkpoint = file
        .checkpoint()
        .expect("flushing leaves the confirmed prefix as a checkpoint");
    assert!(!checkpoint.upload_id.is_empty());
    assert_eq!(checkpoint.part_size, part_size as u64);
    assert_eq!(
        checkpoint.offset,
        (2 * part_size) as u64,
        "the tail part stays out of the confirmed prefix"
    );
    assert!(
        checkpoint.crc64.is_some(),
        "the service answers every part with a CRC64"
    );
    assert_eq!(file.position(), content.len() as u64);

    file.shutdown().await.expect("shutdown failed");
    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), content.len() as i64);

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, content, "the parts are joined in order");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_create_writable_object_applies_the_create_parameter() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-parameter");
    let part_size = 100 * 1024;

    create_bucket(&client, &bucket).await;

    let mut metadata = std::collections::HashMap::new();
    metadata.insert("source".to_string(), "integration".to_string());
    let options = CreateOptions::default()
        .part_size(part_size)
        .create_parameter(
            PutObjectRequest::default()
                .with_content_type("text/plain")
                .with_metadata(metadata)
                .with_tagging("level=1"),
        );
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    file.write_all(&content_of(2 * part_size))
        .await
        .expect("write_all failed");
    file.shutdown().await.expect("shutdown failed");

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_type(), "text/plain");
    assert_eq!(
        head.headers().get("x-oss-meta-source"),
        Some("integration"),
        "the user metadata travels with InitiateMultipartUpload"
    );

    let tags = client
        .get_object_tagging(
            &GetObjectTaggingRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("get_object_tagging failed");
    let pairs: Vec<String> = tags
        .tags()
        .iter()
        .map(|tag| {
            format!(
                "{}={}",
                tag.key.as_deref().unwrap_or(""),
                tag.value.as_deref().unwrap_or("")
            )
        })
        .collect();
    assert_eq!(pairs, ["level=1".to_string()]);

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_writable_object_resumes_from_a_checkpoint() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-resume");
    let part_size = 100 * 1024;

    create_bucket(&client, &bucket).await;

    let content = content_of(3 * part_size);
    let options = CreateOptions::default().part_size(part_size);
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    file.write_all(&content[..2 * part_size])
        .await
        .expect("write_all failed");
    file.flush().await.expect("flush failed");
    let checkpoint = file
        .checkpoint()
        .expect("two full parts stand confirmed after a flush");
    assert_eq!(checkpoint.offset, (2 * part_size) as u64);
    drop(file);

    let mut file = client
        .open_writable_object(&bucket, &key, &checkpoint)
        .await
        .expect("open_writable_object failed");
    assert_eq!(
        file.position(),
        checkpoint.offset,
        "the resumed handle starts at the confirmed prefix"
    );
    file.write_all(&content[2 * part_size..])
        .await
        .expect("write_all failed");
    file.shutdown().await.expect("shutdown failed");

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, content, "the replayed tail completes the object");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_writable_object_rejects_a_spent_checkpoint() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-spent");
    let part_size = 100 * 1024;

    create_bucket(&client, &bucket).await;

    let options = CreateOptions::default().part_size(part_size);
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    file.write_all(&content_of(2 * part_size))
        .await
        .expect("write_all failed");
    file.flush().await.expect("flush failed");
    let checkpoint = file
        .checkpoint()
        .expect("two full parts stand confirmed after a flush");
    file.abort().await.expect("abort failed");

    let err = client
        .open_writable_object(&bucket, &key, &checkpoint)
        .await
        .expect_err("resuming an aborted upload fails");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);
    assert!(
        err.downcast_ref::<std::io::Error>().is_none(),
        "the dead upload comes back as the service error, not as an I/O error"
    );

    let err = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect_err("an aborted upload publishes no object");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);

    // A spent checkpoint is dropped and the key is written from scratch.
    let content = content_of(4096);
    let mut file = client
        .create_writable_object(&bucket, &key)
        .expect("create_writable_object failed");
    file.write_all(&content).await.expect("write_all failed");
    file.shutdown().await.expect("shutdown failed");

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, content, "a fresh session takes over the key");

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_create_writable_object_publishes_an_empty_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-empty");

    create_bucket(&client, &bucket).await;

    let mut file = client
        .create_writable_object(&bucket, &key)
        .expect("create_writable_object failed");
    file.shutdown().await.expect("shutdown failed");
    assert_eq!(file.position(), 0);

    let head = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), 0);

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_create_writable_object_with_foreground_io() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-foreground");
    let part_size = 100 * 1024;

    create_bucket(&client, &bucket).await;

    let content = content_of(3 * part_size);
    let options = CreateOptions::default()
        .part_size(part_size)
        .parallel_num(2)
        .background_io(false);
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    for chunk in content.chunks(8 * 1024) {
        file.write_all(chunk).await.expect("write_all failed");
    }
    file.flush().await.expect("flush failed");
    let checkpoint = file
        .checkpoint()
        .expect("a foreground flush confirms every dispatched part");
    assert_eq!(checkpoint.offset, (3 * part_size) as u64);
    file.shutdown().await.expect("shutdown failed");

    let mut file = client
        .open_object(&bucket, &key)
        .await
        .expect("open_object failed");
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .await
        .expect("read_to_end failed");
    assert_eq!(bytes, content);

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_open_writable_object_rejects_a_checkpoint_ahead_of_the_service() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-mismatch");
    let part_size = 100 * 1024;

    create_bucket(&client, &bucket).await;

    let options = CreateOptions::default()
        .part_size(part_size)
        .parallel_num(1);
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    file.write_all(&content_of(2 * part_size))
        .await
        .expect("write_all failed");
    file.flush().await.expect("flush failed");
    let checkpoint = file
        .checkpoint()
        .expect("two full parts stand confirmed after a flush");
    drop(file);

    let ahead = WriteCheckpoint {
        offset: checkpoint.offset + part_size as u64,
        ..checkpoint.clone()
    };
    let err = client
        .open_writable_object(&bucket, &key, &ahead)
        .await
        .expect_err("a checkpoint ahead of the service is refused");
    let err = err.downcast_ref::<std::io::Error>().unwrap();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    assert!(
        err.to_string().contains("confirmed parts are missing"),
        "{err}"
    );

    let short = WriteCheckpoint {
        offset: checkpoint.offset - part_size as u64,
        ..checkpoint.clone()
    };
    let err = client
        .open_writable_object(&bucket, &key, &short)
        .await
        .expect_err("a checkpoint whose checksum no longer matches is refused");
    let err = err.downcast_ref::<std::io::Error>().unwrap();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    assert!(err.to_string().contains("CRC64"), "{err}");

    let mut file = client
        .open_writable_object(&bucket, &key, &checkpoint)
        .await
        .expect("open_writable_object failed");
    assert_eq!(
        file.position(),
        checkpoint.offset,
        "the true snapshot resumes"
    );
    file.abort().await.expect("abort failed");

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_create_writable_object_reports_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let client = make_client(&cfg, "ak", "sk");
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("write-no-permission");
    let part_size = 100 * 1024;

    create_bucket(&default_client(&cfg), &bucket).await;

    let options = CreateOptions::default()
        .part_size(part_size)
        .background_io(false);
    let mut file = client
        .create_writable_object_with_options(&bucket, &key, &options)
        .expect("create_writable_object_with_options failed");
    file.write_all(&content_of(part_size))
        .await
        .expect("write_all failed");
    let err = file
        .flush()
        .await
        .expect_err("flush reports the part upload that was refused");
    assert_eq!(err.kind(), ErrorKind::Other);
    assert!(err.to_string().contains("InvalidAccessKeyId"), "{err}");
    assert!(
        err.source().is_none(),
        "the writer hands out an I/O error, and the service details live in its text"
    );
    assert!(
        file.checkpoint().is_none(),
        "a refused upload confirms no part"
    );

    let mut file = client
        .create_writable_object(&bucket, &key)
        .expect("create_writable_object failed");
    file.write_all(b"small").await.expect("write_all failed");
    let err = file
        .shutdown()
        .await
        .expect_err("shutdown reports the put_object that was refused");
    assert!(err.to_string().contains("InvalidAccessKeyId"), "{err}");

    let err = default_client(&cfg)
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await
        .expect_err("a writer that failed publishes no object");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);

    delete_bucket(&default_client(&cfg), &bucket).await;
}
