// Integration tests for CopyObject: basic copy, metadata directive,
// storage class, forbid-overwrite, missing source, the required source key and
// percent-encoded source names.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::ServiceError;
use alibabacloud_oss_sdk_rust_v2::models::{CopyObjectRequest, DeleteObjectRequest};

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_basic() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("copy-src");
    let dest = unique_key("copy-dst");
    let content = "copy object content";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &source, content).await;

    let result = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            source_bucket: Some(bucket.clone()),
            source_key: Some(source.clone()),
            ..Default::default()
        })
        .await
        .expect("copy_object failed");
    assert_eq!(result.status(), 200);
    assert!(!result.etag().is_empty());
    assert!(
        result.last_modified_time().is_some(),
        "LastModified: {:?}",
        result.headers().get("LastModified")
    );

    // The destination must hold the same bytes.
    assert_eq!(get_data(&client, &bucket, &dest).await, content.as_bytes());

    for key in [&source, &dest] {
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

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_metadata_directive_replace() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("copy-meta-src");
    let dest = unique_key("copy-meta-dst");

    create_bucket(&client, &bucket).await;

    let mut request: alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest =
        alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            body: Some(alibabacloud_oss_sdk_rust_v2::RequestBody::from_string(
                "meta copy".to_string(),
            )),
            content_type: Some("text/plain".to_string()),
            ..Default::default()
        };
    request.set_header("x-oss-meta-origin", "source");
    client
        .put_object(&request)
        .await
        .expect("put_object failed");

    // REPLACE directive with new metadata.
    let mut copy = CopyObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(dest.clone()),
        source_bucket: Some(bucket.clone()),
        source_key: Some(source.clone()),
        metadata_directive: Some("REPLACE".to_string()),
        ..Default::default()
    };
    copy.set_header("Content-Type", "application/octet-stream");
    copy.set_header("x-oss-meta-origin", "replaced");
    let result = client.copy_object(&copy).await.expect("copy_object failed");
    assert_eq!(result.status(), 200);

    let head = client
        .head_object(&alibabacloud_oss_sdk_rust_v2::models::HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.headers().get("x-oss-meta-origin"), Some("replaced"));
    assert_eq!(head.content_type(), "application/octet-stream");

    for key in [&source, &dest] {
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

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_forbid_overwrite() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("copy-fo-src");
    let dest = unique_key("copy-fo-dst");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &source, "source").await;
    put_text(&client, &bucket, &dest, "existing destination").await;

    let err = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            source_bucket: Some(bucket.clone()),
            source_key: Some(source.clone()),
            forbid_overwrite: Some("true".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("forbid-overwrite copy should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 409);
    assert_eq!(e.error_code(), "FileAlreadyExists");

    // The destination must be untouched.
    assert_eq!(
        get_data(&client, &bucket, &dest).await,
        b"existing destination"
    );

    for key in [&source, &dest] {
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

#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_nonexistent_source() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(unique_key("copy-missing-dst")),
            source_bucket: Some(bucket.clone()),
            source_key: Some("no-such-source.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("copy from missing source should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}

/// A missing source key is rejected before the request is signed and sent, so the
/// caller sees a parameter error rather than a service 400. No bucket is created: the
/// call never reaches the network.
#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_requires_source_key() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(unique_key("copy-no-src-dst")),
            ..Default::default()
        })
        .await
        .expect_err("a copy without a source key should fail");
    assert!(
        err.downcast_ref::<ServiceError>().is_none(),
        "expected the client-side parameter error, got a service error: {err}"
    );
    assert!(err.to_string().contains("source_key"), "{err}");
}

/// The source key is percent-encoded into x-oss-copy-source, '/' included, so a name
/// that carries a header-hostile character still resolves to the object it names.
/// Left raw, '?' would read as the versionId separator, '#' would truncate the value,
/// a bare '%' or a literal "%2F" would decode into some other name, and a space would
/// not survive the header at all. The keys are literals because each run owns a fresh
/// bucket.
#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_special_char_source() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let content = "special char source";

    let sources = [
        "test-oss-object/中文 目录/文件.txt",
        "test-oss-object/plus+hash#quest?ion=1&percent%2F.txt",
        "test-oss-object/a/b/c/d--e__f~g.txt",
        "test-oss-object/100%.txt and space",
    ];

    create_bucket(&client, &bucket).await;

    for (index, source) in sources.iter().enumerate() {
        put_text(&client, &bucket, source, content).await;

        let dest = unique_key(&format!("copy-special-dst-{index}"));
        let result = client
            .copy_object(&CopyObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(dest.clone()),
                source_bucket: Some(bucket.clone()),
                source_key: Some((*source).to_string()),
                ..Default::default()
            })
            .await
            .unwrap_or_else(|e| panic!("copy_object for {source} failed: {e}"));
        assert_eq!(result.status(), 200);
        assert_eq!(
            get_data(&client, &bucket, &dest).await,
            content.as_bytes(),
            "the copy of {source} did not carry the source bytes"
        );

        for key in [(*source).to_string(), dest] {
            client
                .delete_object(&DeleteObjectRequest {
                    bucket: Some(bucket.clone()),
                    key: Some(key),
                    ..Default::default()
                })
                .await
                .expect("delete_object failed");
        }
    }

    delete_bucket(&client, &bucket).await;
}

/// The service percent-decodes x-oss-copy-source, so the escape is what tells a
/// literal "%2F" inside a name apart from a real '/' separator. Both objects exist
/// here with different bytes: a request that left the source key unencoded would
/// resolve "%2F" into a slash and copy the other object, and the assertion below is
/// what distinguishes the two.
#[tokio::test]
#[serial_test::serial]
async fn test_copy_object_encoded_source_is_a_different_object() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let slash = "test-oss-object/d/one.txt";
    let literal = "test-oss-object/d%2Fone.txt";

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, slash, "the slashed object").await;
    put_text(&client, &bucket, literal, "the literal object").await;

    let dest = unique_key("copy-encoded-dst");
    client
        .copy_object(&CopyObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(dest.clone()),
            source_bucket: Some(bucket.clone()),
            source_key: Some(literal.to_string()),
            ..Default::default()
        })
        .await
        .expect("copy_object failed");
    assert_eq!(
        get_data(&client, &bucket, &dest).await,
        b"the literal object"
    );

    for key in [slash.to_string(), literal.to_string(), dest] {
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
