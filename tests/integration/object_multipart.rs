// Integration tests for multipart upload operations:
// InitiateMultipartUpload, UploadPart, UploadPartCopy, ListParts,
// CompleteMultipartUpload, AbortMultipartUpload, ListMultipartUploads.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::models::{
    AbortMultipartUploadRequest, CompleteMultipartUpload, CompleteMultipartUploadRequest,
    DeleteObjectRequest, InitiateMultipartUploadRequest, ListMultipartUploadsRequest,
    ListPartsRequest, Part, UploadPartCopyRequest, UploadPartRequest,
};
use bytes::Bytes;

async fn initiate(
    client: &alibabacloud_oss_sdk_rust_v2::client::Client,
    bucket: &str,
    key: &str,
) -> String {
    let result = client
        .initiate_multipart_upload(&InitiateMultipartUploadRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            ..Default::default()
        })
        .await
        .expect("initiate_multipart_upload failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.bucket(), bucket);
    assert_eq!(result.key(), key);
    assert!(!result.upload_id().is_empty(), "uploadId missing");
    result.upload_id().to_string()
}

async fn upload_part(
    client: &alibabacloud_oss_sdk_rust_v2::client::Client,
    bucket: &str,
    key: &str,
    upload_id: &str,
    part_number: i32,
    data: Vec<u8>,
) -> String {
    let result = client
        .upload_part(&UploadPartRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            upload_id: Some(upload_id.to_string()),
            part_number: Some(part_number),
            body: Some(RequestBody::from_bytes(Bytes::from(data))),
            ..Default::default()
        })
        .await
        .expect("upload_part failed");
    assert_eq!(result.status(), 200);
    result.etag().to_string()
}

#[tokio::test]
#[serial_test::serial]
async fn test_multipart_upload_full_flow() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("multipart");

    create_bucket(&client, &bucket).await;

    let upload_id = initiate(&client, &bucket, &key).await;

    // Two 100KB parts (minimum part size except for the last one).
    let part1 = vec![b'a'; 100 * 1024];
    let part2 = vec![b'b'; 100 * 1024];
    let etag1 = upload_part(&client, &bucket, &key, &upload_id, 1, part1.clone()).await;
    let etag2 = upload_part(&client, &bucket, &key, &upload_id, 2, part2.clone()).await;

    // ListParts must report both parts with their sizes and etags.
    let listed = client
        .list_parts(&ListPartsRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            ..Default::default()
        })
        .await
        .expect("list_parts failed");
    assert_eq!(listed.status(), 200);
    assert_eq!(listed.upload_id(), upload_id);
    assert_eq!(listed.parts().len(), 2);
    assert_eq!(listed.parts()[0].part_number, Some(1));
    assert_eq!(listed.parts()[0].size, Some(part1.len() as i64));
    assert_eq!(listed.parts()[1].part_number, Some(2));
    assert_eq!(listed.parts()[1].size, Some(part2.len() as i64));

    // Complete and verify the assembled content.
    let completed = client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            complete_multipart_upload: Some(CompleteMultipartUpload {
                parts: vec![
                    Part {
                        part_number: Some(1),
                        etag: Some(etag1),
                        ..Default::default()
                    },
                    Part {
                        part_number: Some(2),
                        etag: Some(etag2),
                        ..Default::default()
                    },
                ],
            }),
            ..Default::default()
        })
        .await
        .expect("complete_multipart_upload failed");
    assert_eq!(completed.status(), 200);
    assert_eq!(completed.bucket(), bucket);
    assert_eq!(completed.key(), key);
    assert!(!completed.etag().is_empty());

    let mut expected = part1;
    expected.extend_from_slice(&part2);
    assert_eq!(get_data(&client, &bucket, &key).await, expected);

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
async fn test_upload_part_copy() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("mpc-src");
    let key = unique_key("mpc-dst");

    create_bucket(&client, &bucket).await;

    let content = vec![b'c'; 100 * 1024];
    let source_put = client
        .put_object(&alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.clone()),
            body: Some(RequestBody::from_bytes(Bytes::from(content.clone()))),
            ..Default::default()
        })
        .await
        .expect("put_object source failed");
    assert!(!source_put.etag().is_empty());

    let upload_id = initiate(&client, &bucket, &key).await;

    let copied = client
        .upload_part_copy(&UploadPartCopyRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            part_number: Some(1),
            source_bucket: Some(bucket.clone()),
            source_key: Some(source.clone()),
            ..Default::default()
        })
        .await
        .expect("upload_part_copy failed");
    assert_eq!(copied.status(), 200);
    assert!(
        copied.last_modified_time().is_some(),
        "the <CopyPartResult><LastModified> element must parse: {:?}",
        copied
    );
    let etag = copied.etag().to_string();

    client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            complete_multipart_upload: Some(CompleteMultipartUpload {
                parts: vec![Part {
                    part_number: Some(1),
                    etag: Some(etag),
                    ..Default::default()
                }],
            }),
            ..Default::default()
        })
        .await
        .expect("complete_multipart_upload failed");

    assert_eq!(get_data(&client, &bucket, &key).await, content);

    for k in [&source, &key] {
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

/// UploadPartCopy encodes the source key the same way CopyObject does, so a part can
/// be copied from a name that carries a slash, a space or a literal escape.
#[tokio::test]
#[serial_test::serial]
async fn test_upload_part_copy_special_char_source() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = "test-oss-object/中文 目录/part%2F源+数据.bin";
    let key = unique_key("mpc-special-dst");

    create_bucket(&client, &bucket).await;

    let content = vec![b'c'; 100 * 1024];
    client
        .put_object(&alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(source.to_string()),
            body: Some(RequestBody::from_bytes(Bytes::from(content.clone()))),
            ..Default::default()
        })
        .await
        .expect("put_object source failed");

    let upload_id = initiate(&client, &bucket, &key).await;

    let copied = client
        .upload_part_copy(&UploadPartCopyRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            part_number: Some(1),
            source_bucket: Some(bucket.clone()),
            source_key: Some(source.to_string()),
            ..Default::default()
        })
        .await
        .expect("upload_part_copy failed");
    assert_eq!(copied.status(), 200);
    let etag = copied.etag().to_string();

    client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            complete_multipart_upload: Some(CompleteMultipartUpload {
                parts: vec![Part {
                    part_number: Some(1),
                    etag: Some(etag),
                    ..Default::default()
                }],
            }),
            ..Default::default()
        })
        .await
        .expect("complete_multipart_upload failed");

    assert_eq!(get_data(&client, &bucket, &key).await, content);

    for k in [source.to_string(), key] {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(k),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_abort_multipart_upload() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("abort");

    create_bucket(&client, &bucket).await;

    let upload_id = initiate(&client, &bucket, &key).await;
    upload_part(
        &client,
        &bucket,
        &key,
        &upload_id,
        1,
        vec![b'x'; 100 * 1024],
    )
    .await;

    let aborted = client
        .abort_multipart_upload(&AbortMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            ..Default::default()
        })
        .await
        .expect("abort_multipart_upload failed");
    assert_eq!(aborted.status(), 204);

    // After abort the upload id is gone: ListParts fails with NoSuchUpload.
    let err = client
        .list_parts(&ListPartsRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id.clone()),
            ..Default::default()
        })
        .await
        .expect_err("list_parts after abort should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchUpload");

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_abort_nonexistent_upload() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .abort_multipart_upload(&AbortMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            upload_id: Some("nonexistent-upload-id".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("abort of nonexistent upload should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchUpload");

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_multipart_uploads() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("list-uploads");

    create_bucket(&client, &bucket).await;

    let upload_id = initiate(&client, &bucket, &key).await;

    let listed = client
        .list_multipart_uploads(&ListMultipartUploadsRequest {
            bucket: Some(bucket.clone()),
            prefix: Some("test-oss-object/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_multipart_uploads failed");
    assert_eq!(listed.status(), 200);
    assert_eq!(listed.bucket(), bucket);
    let found = listed
        .uploads()
        .iter()
        .find(|u| u.upload_id.as_deref() == Some(upload_id.as_str()))
        .expect("initiated upload not listed");
    assert_eq!(found.key.as_deref(), Some(key.as_str()));

    // Cleanup the ongoing upload, then the bucket.
    client
        .abort_multipart_upload(&AbortMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id),
            ..Default::default()
        })
        .await
        .expect("abort_multipart_upload failed");
    delete_bucket(&client, &bucket).await;
}

/// A callback to an address that never answers leaves the object assembled and is
/// reported through the callback body instead of the XML result.
#[tokio::test]
#[serial_test::serial]
async fn test_complete_multipart_upload_with_callback() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("multipart-callback");
    let part = vec![b'a'; 100 * 1024];

    create_bucket(&client, &bucket).await;

    let upload_id = initiate(&client, &bucket, &key).await;
    let etag = upload_part(&client, &bucket, &key, &upload_id, 1, part.clone()).await;

    let result = client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            upload_id: Some(upload_id),
            callback: Some(callback_param(
                UNREACHABLE_CALLBACK_URL,
                "bucket=${bucket}&object=${object}",
            )),
            complete_multipart_upload: Some(CompleteMultipartUpload {
                parts: vec![Part {
                    part_number: Some(1),
                    etag: Some(etag),
                    ..Default::default()
                }],
            }),
            ..Default::default()
        })
        .await
        .expect("complete_multipart_upload failed");
    assert_eq!(result.status(), 203);
    assert!(
        result
            .callback_result()
            .unwrap_or_default()
            .contains("CallbackFailed"),
        "callback body: {:?}",
        result.callback_result()
    );
    // The callback body replaces the XML result, so none of it is read.
    assert_eq!(result.bucket(), "");
    assert_eq!(result.etag(), "");
    assert_eq!(get_data(&client, &bucket, &key).await, part);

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
