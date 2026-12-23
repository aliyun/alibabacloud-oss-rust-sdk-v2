// Integration tests for basic object operations:
// PutObject (text/bytes/empty/stream/custom headers/CRC64/progress/callback),
// GetObject (full/range/streaming read), HeadObject (conditions), DeleteObject,
// RestoreObject and CleanRestoredObject.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::models::{
    CleanRestoredObjectRequest, Delete, DeleteMultipleObjectsRequest, DeleteObjectRequest,
    GetObjectRequest, HeadObjectRequest, JobParameters, ObjectIdentifier, PutObjectRequest,
    RestoreObjectRequest, RestoreRequest,
};
use alibabacloud_oss_v2::utils::calc_crc64;
use alibabacloud_oss_v2::{
    ByteStream, OperationOptions, RequestBody, ServiceError, TransportError, TransportErrorCode,
};
use bytes::Bytes;
use futures_util::TryStreamExt;
use std::task::Poll;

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
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.content_length(), content.len() as i64);
    assert_eq!(head.etag(), put.etag());

    let delete = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(delete.status(), 204);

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
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(bytes_key.clone()),
            body: Some(RequestBody::from_bytes(Bytes::from(binary.clone()))),
            ..Default::default()
        })
        .await
        .expect("put_object bytes failed");
    assert_eq!(result.status(), 200);
    assert_eq!(get_data(&client, &bucket, &bytes_key).await, binary);

    // Empty content roundtrip.
    let empty_key = unique_key("empty");
    put_text(&client, &bucket, &empty_key, "").await;
    assert!(get_data(&client, &bucket, &empty_key).await.is_empty());

    for k in [&bytes_key, &empty_key] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(k.to_string()),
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
    let content: Vec<u8> = (0..SIZE).map(|i| b'A' + (i % 26) as u8).collect();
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
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_stream(
                ByteStream::new(stream),
                Some(SIZE as u64),
            )),
            ..Default::default()
        })
        .await
        .expect("put_object stream failed");
    assert_eq!(result.status(), 200);
    assert!(!result.etag().is_empty());

    let data = get_data(&client, &bucket, &key).await;
    assert_eq!(data.len(), SIZE);
    assert_eq!(data, content);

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
async fn test_put_object_custom_headers() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("headers");

    create_bucket(&client, &bucket).await;

    let mut request = PutObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        body: Some(RequestBody::from_string("with headers".to_string())),
        content_type: Some("text/plain".to_string()),
        cache_control: Some("max-age=3600".to_string()),
        ..Default::default()
    };
    request.set_header("x-oss-meta-author", "test-user");
    let result = client
        .put_object(&request)
        .await
        .expect("put_object failed");
    assert_eq!(result.status(), 200);

    // The user metadata and standard headers must come back on HEAD.
    let head = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.headers().get("x-oss-meta-author"), Some("test-user"));
    assert_eq!(head.content_type(), "text/plain");
    assert_eq!(head.headers().get("cache-control"), Some("max-age=3600"));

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
async fn test_put_object_detected_content_type() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("detect");

    create_bucket(&client, &bucket).await;

    // No Content-Type is set, so the object name decides it.
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string("detected".to_string())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");

    let head = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.content_type(), "text/plain");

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
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            range: Some("bytes=0-9".to_string()),
            ..Default::default()
        })
        .await
        .expect("get_object range failed");
    assert_eq!(result.status(), 206);
    assert!(!result.content_range().is_empty());
    assert_eq!(read_body(&mut result).await, b"0123456789");

    // Out-of-bounds end: OSS ignores the invalid range and returns 200 full.
    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            range: Some(format!("bytes=0-{}", content.len())),
            ..Default::default()
        })
        .await
        .expect("get_object invalid range failed");
    assert_eq!(result.status(), 200);
    assert_eq!(read_body(&mut result).await, content.as_bytes());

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
async fn test_get_object_reads_chunks() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("chunked");
    let content = "chunked download through the borrowed stream";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object failed");

    let mut data = Vec::new();
    while let Some(chunk) = result.body_mut().try_next().await.expect("read chunk") {
        data.extend_from_slice(&chunk);
    }
    assert_eq!(data, content.as_bytes());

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

/// A read dropped while it waits on the body leaves the stream with the result,
/// so the rest of the object still arrives on the next read.
#[tokio::test]
#[serial_test::serial]
async fn test_get_object_a_cancelled_read_keeps_the_body() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("cancelled-read");
    let content: Vec<u8> = (0..512 * 1024).map(|i| b'a' + (i % 26) as u8).collect();

    create_bucket(&client, &bucket).await;
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(Bytes::from(content.clone()))),
            ..Default::default()
        })
        .await
        .expect("put_object failed");

    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object failed");

    // A poll that already holds a chunk is awaited to the end, and only a poll
    // reporting that the read waits on the body is dropped.
    let mut data = Vec::new();
    let mut cancelled = false;
    while !cancelled {
        let mut read = result.body_mut().try_next();
        match poll_once(&mut read) {
            Poll::Ready(chunk) => match chunk.expect("read chunk failed") {
                Some(chunk) => data.extend_from_slice(&chunk),
                None => break,
            },
            Poll::Pending => cancelled = true,
        }
    }
    assert!(cancelled, "no read ever waited on the body");
    assert!(
        data.len() < content.len(),
        "the read had already finished: {}",
        data.len()
    );

    while let Some(chunk) = result.body_mut().try_next().await.expect("read chunk") {
        data.extend_from_slice(&chunk);
    }
    assert_eq!(data, content, "the body left behind by the read is lost");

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

/// A small body is read inside the transport and arrives as one chunk; a body
/// above the threshold arrives a piece at a time.
#[tokio::test]
#[serial_test::serial]
async fn test_get_object_reads_a_small_body_inside_the_transport() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let small_key = unique_key("small-body");
    let large_key = unique_key("large-body");
    let small: Vec<u8> = (0..32 * 1024).map(|i| b'a' + (i % 26) as u8).collect();
    let large: Vec<u8> = (0..1024 * 1024).map(|i| b'A' + (i % 26) as u8).collect();

    create_bucket(&client, &bucket).await;
    for (key, body) in [(&small_key, &small), (&large_key, &large)] {
        client
            .put_object(&PutObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                body: Some(RequestBody::from_bytes(Bytes::from(body.clone()))),
                ..Default::default()
            })
            .await
            .expect("put_object failed");
    }

    let mut chunks = Vec::new();
    for (key, body) in [(&small_key, &small), (&large_key, &large)] {
        let mut result = client
            .get_object(&GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            })
            .await
            .expect("get_object failed");
        let mut data = Vec::new();
        let mut count = 0;
        while let Some(chunk) = result.body_mut().try_next().await.expect("read chunk") {
            count += 1;
            data.extend_from_slice(&chunk);
        }
        assert_eq!(data, *body);
        chunks.push(count);
    }
    assert_eq!(chunks[0], 1, "the small body did not arrive read");
    assert!(chunks[1] > 1, "the large body was read inside the send");

    for key in [&small_key, &large_key] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.to_string()),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

/// A per-call timeout shorter than a round trip ends the attempt at the wait for a
/// response head, and the failure carries the transport's timeout code.
#[tokio::test]
#[serial_test::serial]
async fn test_get_object_operation_timeout_bounds_the_head() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("per-call-timeout");
    let content = "a body read under a per-call timeout";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    let err = client
        .get_object_with_options(
            &GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            OperationOptions::default().with_timeout(Duration::from_millis(1)),
        )
        .await
        .expect_err("a head cannot arrive inside 1ms");
    let error = err
        .downcast_ref::<TransportError>()
        .expect("a transport failure, not one of the caller's");
    assert_eq!(error.code(), TransportErrorCode::Timeout);

    let data = get_data(&client, &bucket, &key).await;
    assert_eq!(data, content.as_bytes());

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

/// The span of a send reaches the streamed body it hands out: a reader that pauses
/// past it finds the read failing with the transport's timeout code.
#[tokio::test]
#[serial_test::serial]
async fn test_get_object_streamed_body_is_cut_at_the_operation_timeout() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("span-over-the-body");
    const SIZE: usize = 1024 * 1024;
    let content: Vec<u8> = (0..SIZE).map(|i| b'A' + (i % 26) as u8).collect();

    create_bucket(&client, &bucket).await;
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(Bytes::from(content.clone()))),
            ..Default::default()
        })
        .await
        .expect("put_object failed");

    let started = Instant::now();
    let mut result = client
        .get_object_with_options(
            &GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            OperationOptions::default().with_timeout(Duration::from_secs(1)),
        )
        .await
        .expect("get_object failed");

    let mut data = Vec::new();
    let mut paused = false;
    let mut failure = None;
    loop {
        match result.body_mut().try_next().await {
            Ok(Some(chunk)) => {
                data.extend_from_slice(&chunk);
                if !paused {
                    paused = true;
                    tokio::time::sleep(Duration::from_secs(3)).await;
                }
            }
            Ok(None) => break,
            Err(err) => {
                failure = Some(err);
                break;
            }
        }
    }
    let elapsed = started.elapsed();
    let error = failure
        .expect("the paused body is cut by the span")
        .downcast::<TransportError>()
        .expect("a transport failure, not one of the caller's");
    assert_eq!(error.code(), TransportErrorCode::Timeout);
    assert!(
        data.len() < content.len(),
        "the whole body arrived past the span: {}",
        data.len()
    );
    assert!(
        elapsed > Duration::from_secs(3),
        "the read was cut by a clock other than the span: {elapsed:?}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the paused read ran on: {elapsed:?}"
    );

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

/// `timeout_only` leaves the stall clocks out: a small payload is written and read on its
/// span, and a span shorter than a round trip still ends the attempt.
#[tokio::test]
#[serial_test::serial]
async fn test_put_get_object_with_timeout_only() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("timeout-only");
    let content = "a small payload written and read on the span alone";

    create_bucket(&client, &bucket).await;

    client
        .put_object_with_options(
            &PutObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                body: Some(RequestBody::from_bytes(Bytes::from(
                    content.as_bytes().to_vec(),
                ))),
                ..Default::default()
            },
            OperationOptions::default()
                .with_timeout(Duration::from_secs(30))
                .with_timeout_only(true),
        )
        .await
        .expect("put_object_with_options failed");

    let mut result = client
        .get_object_with_options(
            &GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            OperationOptions::default()
                .with_timeout(Duration::from_secs(30))
                .with_timeout_only(true),
        )
        .await
        .expect("get_object_with_options failed");

    let mut data = Vec::new();
    loop {
        match result.body_mut().try_next().await {
            Ok(Some(chunk)) => data.extend_from_slice(&chunk),
            Ok(None) => break,
            Err(err) => panic!("the read was cut: {err}"),
        }
    }
    assert_eq!(data, content.as_bytes());

    let err = client
        .get_object_with_options(
            &GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            OperationOptions::default()
                .with_timeout(Duration::from_millis(1))
                .with_timeout_only(true),
        )
        .await
        .expect_err("a head cannot arrive inside 1ms");
    let error = err
        .downcast_ref::<TransportError>()
        .expect("a transport failure, not one of the caller's");
    assert_eq!(error.code(), TransportErrorCode::Timeout);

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
async fn test_head_object_conditions() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("conditions");

    create_bucket(&client, &bucket).await;
    let put = put_text(&client, &bucket, &key, "conditional head").await;
    let etag = put.etag().to_string();

    // if-none-match with a different ETag: object is returned (200).
    let result = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            if_none_match: Some("\"non-matching-etag\"".to_string()),
            ..Default::default()
        })
        .await
        .expect("head_object if_none_match failed");
    assert_eq!(result.status(), 200);

    // if-match with the actual ETag: precondition passes (200).
    let result = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            if_match: Some(etag),
            ..Default::default()
        })
        .await
        .expect("head_object if_match failed");
    assert_eq!(result.status(), 200);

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
async fn test_delete_nonexistent_object_is_idempotent() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Deleting a missing key succeeds with 204 (idempotent).
    let result = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect("delete_object should be idempotent");
    assert_eq!(result.status(), 204);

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
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            version_id: Some("CAEQinvalid-version-id".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("invalid versionId should fail");
    let e = err
        .downcast_ref::<ServiceError>()
        .expect("expected ServiceError");
    assert!(
        e.status_code() == 400 || e.status_code() == 404,
        "unexpected status: {}",
        e.status_code()
    );
    assert!(!e.error_code().is_empty());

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
            bucket: Some(bucket.clone()),
            delete: Some(Delete {
                objects: keys
                    .iter()
                    .map(|k| ObjectIdentifier {
                        key: k.clone(),
                        ..Default::default()
                    })
                    .collect(),
                quiet: Some(false),
            }),
            ..Default::default()
        })
        .await
        .expect("delete_multiple_objects failed");
    assert_eq!(result.status(), 200);
    let mut deleted: Vec<&str> = result
        .deleted_objects()
        .iter()
        .filter_map(|d| d.key.as_deref())
        .collect();
    deleted.sort_unstable();
    let mut expected: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
    expected.sort_unstable();
    assert_eq!(deleted, expected);

    // All objects must be gone.
    for k in &keys {
        let err = client
            .head_object(&HeadObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(k.clone()),
                ..Default::default()
            })
            .await
            .expect_err("head after batch delete should fail");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 404);
    }

    // Quiet mode: no per-object entries in the response.
    let quiet_key = unique_key("batch-quiet");
    put_text(&client, &bucket, &quiet_key, "quiet delete").await;
    let result = client
        .delete_multiple_objects(&DeleteMultipleObjectsRequest {
            bucket: Some(bucket.clone()),
            delete: Some(Delete {
                objects: vec![ObjectIdentifier {
                    key: quiet_key.clone(),
                    ..Default::default()
                }],
                quiet: Some(true),
            }),
            ..Default::default()
        })
        .await
        .expect("delete_multiple_objects quiet failed");
    assert_eq!(result.status(), 200);
    assert!(result.deleted_objects().is_empty());
    let err = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(quiet_key),
            ..Default::default()
        })
        .await
        .expect_err("head after quiet delete should fail");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_delete_multiple_objects_key_with_control_chars() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // Control characters are legal in a key but not in XML 1.0.
    let key = format!("{}\u{1}\t\u{1F}-end", unique_key("ctrl"));
    put_text(&client, &bucket, &key, "content").await;

    let result = client
        .delete_multiple_objects(&DeleteMultipleObjectsRequest {
            bucket: Some(bucket.clone()),
            delete: Some(Delete {
                objects: vec![ObjectIdentifier {
                    key: key.clone(),
                    ..Default::default()
                }],
                quiet: Some(false),
            }),
            ..Default::default()
        })
        .await
        .expect("delete_multiple_objects failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.deleted_objects().len(), 1);
    assert_eq!(
        result.deleted_objects()[0].key.as_deref(),
        Some(key.as_str())
    );

    let err = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key),
            ..Default::default()
        })
        .await
        .expect_err("head after batch delete should fail");
    assert_eq!(service_error(err.as_ref()).status_code(), 404);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_crc64_matches_the_body() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("crc64");
    let payload: Vec<u8> = (0..1024 * 1024).map(|i| (i % 251) as u8).collect();
    let crc = calc_crc64(0, &payload).to_string();

    create_bucket(&client, &bucket).await;

    let result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(Bytes::from(payload.clone()))),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(result.hash_crc64(), crc);

    let head = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.hash_crc64(), crc);

    // A body below one chunk is checked the same way.
    let text = "the quick brown fox jumps over the lazy dog";
    let text_key = unique_key("crc64-text");
    let result = put_text(&client, &bucket, &text_key, text).await;
    assert_eq!(
        result.hash_crc64(),
        calc_crc64(0, text.as_bytes()).to_string()
    );

    for key in [key, text_key] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_reports_progress() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("progress");
    let payload: Vec<u8> = (0..128 * 1024 + 5).map(|i| (i % 251) as u8).collect();
    let seen: Arc<Mutex<Vec<(u64, u64, i64)>>> = Arc::new(Mutex::new(Vec::new()));
    let reported = seen.clone();

    create_bucket(&client, &bucket).await;

    let result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_bytes(Bytes::from(payload.clone()))),
            progress: Some(Arc::new(move |increment, transferred, total| {
                reported
                    .lock()
                    .unwrap()
                    .push((increment, transferred, total));
            })),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(result.status(), 200);

    {
        let seen = seen.lock().unwrap();
        let len = payload.len() as u64;
        assert_eq!(seen.last().copied(), Some((5, len, len as i64)));
        assert_eq!(
            seen.iter().map(|(increment, ..)| *increment).sum::<u64>(),
            len
        );
        assert!(
            seen.windows(2).all(|pair| pair[0].1 < pair[1].1),
            "transferred advances: {seen:?}"
        );
        assert!(seen.iter().all(|(_, _, total)| *total == len as i64));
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

/// A callback to an address that never answers leaves the object stored and is
/// reported through the callback body of a 203 response.
#[tokio::test]
#[serial_test::serial]
async fn test_put_object_with_callback() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("callback");
    let content = "hello callback";

    create_bucket(&client, &bucket).await;

    let plain = put_text(&client, &bucket, &key, "hello world").await;
    assert_eq!(plain.callback_result(), None);

    let result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string(content.to_string())),
            callback: Some(callback_param(
                UNREACHABLE_CALLBACK_URL,
                "bucket=${bucket}&object=${object}&uid=${x:uid}",
            )),
            callback_var: Some(callback_var_param("uid", "12345")),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(result.status(), 203);
    assert!(
        result
            .callback_result()
            .unwrap_or_default()
            .contains("CallbackFailed"),
        "callback body: {:?}",
        result.callback_result()
    );
    assert_eq!(get_data(&client, &bucket, &key).await, content.as_bytes());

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

/// Puts an object that has to be restored before it can be read, which is the
/// only state where restoring and cleaning a restore mean something.
async fn put_cold_archive_text(client: &Client, bucket: &str, key: &str, content: &str) {
    client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            storage_class: Some("ColdArchive".to_string()),
            body: Some(RequestBody::from_string(content.to_string())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
}

#[tokio::test]
#[serial_test::serial]
async fn test_restore_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("restore");

    create_bucket(&client, &bucket).await;
    put_cold_archive_text(&client, &bucket, &key, "restore me").await;

    let result = client
        .restore_object(&RestoreObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            restore_request: Some(RestoreRequest {
                days: Some(1),
                job_parameters: Some(JobParameters {
                    tier: Some("Standard".to_string()),
                }),
            }),
            ..Default::default()
        })
        .await
        .expect("restore_object failed");
    assert_eq!(result.status(), 202);

    // A second restore while the first task is still running is refused, which is
    // how a repeated request shows up.
    let err = client
        .restore_object(&RestoreObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect_err("restore while a task is running should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 409);
    assert_eq!(e.error_code(), "RestoreAlreadyInProgress");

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

/// Cleaning is refused while the restore task is still running, because there is
/// no restored copy to release yet.
#[tokio::test]
#[serial_test::serial]
async fn test_clean_restored_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("clean");

    create_bucket(&client, &bucket).await;
    put_cold_archive_text(&client, &bucket, &key, "clean me").await;

    client
        .restore_object(&RestoreObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("restore_object failed");

    let err = client
        .clean_restored_object(&CleanRestoredObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect_err("clean before the restore finished should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 409);
    assert_eq!(e.error_code(), "ArchiveRestoreNotFinished");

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

/// Restoring is refused before the service looks at the object when the
/// credentials do not resolve.
#[tokio::test]
#[serial_test::serial]
async fn test_restore_object_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .restore_object(&RestoreObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("restore with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}
