// Integration tests for basic object operations:
// PutObject (text/bytes/empty/stream/custom headers), GetObject (full/range/
// streaming read), HeadObject (conditions), DeleteObject.

mod common;

use common::*;

use alibabacloud_oss_sdk_rust_v2::client::{BodyDataReader, ByteStream};
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteMultipleObjectsRequest, DeleteObject, DeleteObjectRequest, GetObjectRequest,
    HeadObjectRequest, PutObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::{BodyContent, ServiceError};
use bytes::Bytes;

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_text() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("text");
    let content = "the quick brown fox jumps over the lazy dog";

    create_bucket(&client, &bucket).await;

    let put = put_text(&client, &bucket, &key, content).await;
    let data = get_data(&client, &bucket, &key).await;
    assert_eq!(data, content.as_bytes());

    let head = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length, Some(content.len() as u64));
    assert_eq!(head.etag, put.etag);

    let delete = client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(delete.common.status, http::StatusCode::NO_CONTENT);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_bytes_and_empty() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Binary content roundtrip.
    let binary: Vec<u8> = (0..=255u8).collect();
    let bytes_key = unique_key("bytes");
    let result = client
        .put_object(PutObjectRequest {
            bucket: bucket.clone(),
            key: bytes_key.clone(),
            body: Some(BodyContent::from_bytes(Bytes::from(binary.clone()), None)),
            ..Default::default()
        })
        .await
        .expect("put_object bytes failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert_eq!(get_data(&client, &bucket, &bytes_key).await, binary);

    // Empty content roundtrip.
    let empty_key = unique_key("empty");
    put_text(&client, &bucket, &empty_key, "").await;
    assert!(get_data(&client, &bucket, &empty_key).await.is_empty());

    for k in [&bytes_key, &empty_key] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: bucket.clone(),
                key: k.to_string(),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_stream() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("stream");

    create_bucket(&client, &bucket).await;

    // 1MB of predictable data, streamed in 64KB chunks (not replayable).
    const SIZE: usize = 1024 * 1024;
    let content: Vec<u8> = (0..SIZE).map(|i| (b'A' + (i % 26) as u8) as u8).collect();
    let stream =
        futures_util::stream::unfold((content.clone(), 0usize), |(data, pos)| async move {
            if pos >= data.len() {
                None
            } else {
                let end = (pos + 64 * 1024).min(data.len());
                let chunk = Bytes::from(data[pos..end].to_vec());
                Some((Ok(chunk), (data, end)))
            }
        });
    let result = client
        .put_object(PutObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            body: Some(BodyContent::from_stream(
                ByteStream::new(stream),
                SIZE as u64,
                None,
            )),
            ..Default::default()
        })
        .await
        .expect("put_object stream failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert!(result.etag.is_some());

    let data = get_data(&client, &bucket, &key).await;
    assert_eq!(data.len(), SIZE);
    assert_eq!(data, content);

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_custom_headers() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("headers");

    create_bucket(&client, &bucket).await;

    let mut request = PutObjectRequest {
        bucket: bucket.clone(),
        key: key.clone(),
        body: Some(BodyContent::from_text("with headers".to_string(), None)),
        content_type: Some("text/plain".to_string()),
        cache_control: Some("max-age=3600".to_string()),
        ..Default::default()
    };
    request
        .common
        .headers
        .insert("x-oss-meta-author".to_string(), "test-user".to_string());
    let result = client.put_object(request).await.expect("put_object failed");
    assert_eq!(result.common.status, http::StatusCode::OK);

    // The user metadata and standard headers must come back on HEAD.
    let head = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(
        head.common
            .headers
            .get("x-oss-meta-author")
            .map(|s| s.as_str()),
        Some("test-user")
    );
    assert_eq!(head.content_type.as_deref(), Some("text/plain"));
    assert_eq!(
        head.common.headers.get("cache-control").map(|s| s.as_str()),
        Some("max-age=3600")
    );

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_range() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("range");
    let content = "0123456789abcdefghij";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    // Valid range: 206 with exactly the requested slice.
    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            range: Some("bytes=0-9".to_string()),
            ..Default::default()
        })
        .await
        .expect("get_object range failed");
    assert_eq!(result.common.status, http::StatusCode::PARTIAL_CONTENT);
    assert!(result.content_range.is_some());
    assert_eq!(result.get_all_data().await.unwrap(), b"0123456789");

    // Out-of-bounds end: OSS ignores the invalid range and returns 200 full.
    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            range: Some(format!("bytes=0-{}", content.len())),
            ..Default::default()
        })
        .await
        .expect("get_object invalid range failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert_eq!(result.get_all_data().await.unwrap(), content.as_bytes());

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_try_next() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("try-next");
    let content = "chunked download via try_next";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            ..Default::default()
        })
        .await
        .expect("get_object failed");

    let mut data = Vec::new();
    while let Some(chunk) = result.try_next().await.expect("try_next failed") {
        data.extend_from_slice(&chunk);
    }
    assert_eq!(data, content.as_bytes());

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_head_object_conditions() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("conditions");

    create_bucket(&client, &bucket).await;
    let put = put_text(&client, &bucket, &key, "conditional head").await;
    let etag = put.etag.unwrap();

    // if-none-match with a different ETag: object is returned (200).
    let result = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            if_none_match: Some("\"non-matching-etag\"".to_string()),
            ..Default::default()
        })
        .await
        .expect("head_object if_none_match failed");
    assert_eq!(result.common.status, http::StatusCode::OK);

    // if-match with the actual ETag: precondition passes (200).
    let result = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            if_match: Some(etag),
            ..Default::default()
        })
        .await
        .expect("head_object if_match failed");
    assert_eq!(result.common.status, http::StatusCode::OK);

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_delete_nonexistent_object_is_idempotent() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Deleting a missing key succeeds with 204 (idempotent).
    let result = client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key: "no-such-key.txt".to_string(),
            ..Default::default()
        })
        .await
        .expect("delete_object should be idempotent");
    assert_eq!(result.common.status, http::StatusCode::NO_CONTENT);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_object_invalid_version_id() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("bad-version");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "versioned?").await;

    // A bogus versionId on a non-versioned bucket is a client-visible
    // service error (400 InvalidArgument or 404 NoSuchVersion).
    let err = client
        .get_object(&GetObjectRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            version_id: Some("CAEQinvalid-version-id".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("invalid versionId should fail");
    let e = err
        .downcast_ref::<ServiceError>()
        .expect("expected ServiceError");
    assert!(
        e.status_code == http::StatusCode::BAD_REQUEST
            || e.status_code == http::StatusCode::NOT_FOUND,
        "unexpected status: {}",
        e.status_code
    );
    assert!(!e.code.is_empty());

    client
        .delete_object(&DeleteObjectRequest {
            bucket: bucket.clone(),
            key,
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_delete_multiple_objects() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Include XML-sensitive characters to exercise request-body escaping.
    let keys = vec![
        unique_key("batch-a"),
        unique_key("batch-b"),
        unique_key("amp&and"),
        unique_key("plus+sign"),
        unique_key("space name"),
        unique_key("angle<>"),
        unique_key("quote\"and'"),
    ];
    for k in &keys {
        put_text(&client, &bucket, k, "batch delete").await;
    }

    // Verbose mode: the response lists every deleted key verbatim.
    let result = client
        .delete_multiple_objects(&DeleteMultipleObjectsRequest {
            bucket: bucket.clone(),
            objects: keys
                .iter()
                .map(|k| DeleteObject {
                    key: k.clone(),
                    ..Default::default()
                })
                .collect(),
            quiet: false,
            ..Default::default()
        })
        .await
        .expect("delete_multiple_objects failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    let mut deleted: Vec<&str> = result
        .deleted_objects
        .iter()
        .map(|d| d.key.as_str())
        .collect();
    deleted.sort_unstable();
    let mut expected: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
    expected.sort_unstable();
    assert_eq!(deleted, expected);

    // All objects must be gone.
    for k in &keys {
        let err = client
            .head_object(&HeadObjectRequest {
                bucket: bucket.clone(),
                key: k.clone(),
                ..Default::default()
            })
            .await
            .expect_err("head after batch delete should fail");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    }

    // Quiet mode: no per-object entries in the response.
    let quiet_key = unique_key("batch-quiet");
    put_text(&client, &bucket, &quiet_key, "quiet delete").await;
    let result = client
        .delete_multiple_objects(&DeleteMultipleObjectsRequest {
            bucket: bucket.clone(),
            objects: vec![DeleteObject {
                key: quiet_key.clone(),
                ..Default::default()
            }],
            quiet: true,
            ..Default::default()
        })
        .await
        .expect("delete_multiple_objects quiet failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert!(result.deleted_objects.is_empty());
    let err = client
        .head_object(&HeadObjectRequest {
            bucket: bucket.clone(),
            key: quiet_key,
            ..Default::default()
        })
        .await
        .expect_err("head after quiet delete should fail");
    assert_eq!(
        service_error(err.as_ref()).status_code,
        http::StatusCode::NOT_FOUND
    );

    delete_bucket(&client, &bucket).await;
}
