// Integration tests for multipart upload operations:
// InitiateMultipartUpload, UploadPart, UploadPartCopy, ListParts,
// CompleteMultipartUpload, AbortMultipartUpload, ListMultipartUploads.

mod common;

use common::*;

use alibabacloud_oss_sdk_rust_v2::models::{
    AbortMultipartUploadRequest, CompleteMultipartUploadPart, CompleteMultipartUploadRequest,
    DeleteObjectRequest, InitiateMultipartUploadRequest, ListMultipartUploadsRequest,
    ListPartsRequest, UploadPartCopyRequest, UploadPartRequest,
};
use alibabacloud_oss_sdk_rust_v2::BodyContent;
use bytes::Bytes;

async fn initiate(
    client: &alibabacloud_oss_sdk_rust_v2::client::Client,
    bucket: &str,
    key: &str,
) -> String {
    let result = client
        .initiate_multipart_upload(&InitiateMultipartUploadRequest {
            bucket: bucket.to_string(),
            key: key.to_string(),
            ..Default::default()
        })
        .await
        .expect("initiate_multipart_upload failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    assert_eq!(result.bucket.as_deref(), Some(bucket));
    assert_eq!(result.key.as_deref(), Some(key));
    result.upload_id.expect("uploadId missing")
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
        .upload_part(UploadPartRequest {
            bucket: bucket.to_string(),
            key: key.to_string(),
            upload_id: upload_id.to_string(),
            part_number,
            body: Some(BodyContent::from_bytes(Bytes::from(data), None)),
            ..Default::default()
        })
        .await
        .expect("upload_part failed");
    assert_eq!(result.common.status, http::StatusCode::OK);
    result.etag.expect("part etag missing")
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
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id: upload_id.clone(),
            ..Default::default()
        })
        .await
        .expect("list_parts failed");
    assert_eq!(listed.common.status, http::StatusCode::OK);
    assert_eq!(listed.upload_id.as_deref(), Some(upload_id.as_str()));
    assert_eq!(listed.parts.len(), 2);
    assert_eq!(listed.parts[0].part_number, 1);
    assert_eq!(listed.parts[0].size, part1.len() as i64);
    assert_eq!(listed.parts[1].part_number, 2);
    assert_eq!(listed.parts[1].size, part2.len() as i64);

    // Complete and verify the assembled content.
    let completed = client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id: upload_id.clone(),
            parts: vec![
                CompleteMultipartUploadPart {
                    part_number: 1,
                    etag: etag1,
                },
                CompleteMultipartUploadPart {
                    part_number: 2,
                    etag: etag2,
                },
            ],
            ..Default::default()
        })
        .await
        .expect("complete_multipart_upload failed");
    assert_eq!(completed.common.status, http::StatusCode::OK);
    assert_eq!(completed.bucket.as_deref(), Some(bucket.as_str()));
    assert_eq!(completed.key.as_deref(), Some(key.as_str()));
    assert!(completed.etag.is_some());

    let mut expected = part1;
    expected.extend_from_slice(&part2);
    assert_eq!(get_data(&client, &bucket, &key).await, expected);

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
async fn test_upload_part_copy() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let source = unique_key("mpc-src");
    let key = unique_key("mpc-dst");

    create_bucket(&client, &bucket).await;

    let content = vec![b'c'; 100 * 1024];
    let source_put = client
        .put_object(alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest {
            bucket: bucket.clone(),
            key: source.clone(),
            body: Some(BodyContent::from_bytes(Bytes::from(content.clone()), None)),
            ..Default::default()
        })
        .await
        .expect("put_object source failed");
    assert!(source_put.etag.is_some());

    let upload_id = initiate(&client, &bucket, &key).await;

    let copied = client
        .upload_part_copy(&UploadPartCopyRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id: upload_id.clone(),
            part_number: 1,
            copy_source: format!("/{}/{}", bucket, source),
            ..Default::default()
        })
        .await
        .expect("upload_part_copy failed");
    assert_eq!(copied.common.status, http::StatusCode::OK);
    let etag = copied.etag.expect("copied part etag missing");

    client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id: upload_id.clone(),
            parts: vec![CompleteMultipartUploadPart {
                part_number: 1,
                etag,
            }],
            ..Default::default()
        })
        .await
        .expect("complete_multipart_upload failed");

    assert_eq!(get_data(&client, &bucket, &key).await, content);

    for k in [&source, &key] {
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
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id: upload_id.clone(),
            ..Default::default()
        })
        .await
        .expect("abort_multipart_upload failed");
    assert_eq!(aborted.common.status, http::StatusCode::NO_CONTENT);

    // After abort the upload id is gone: ListParts fails with NoSuchUpload.
    let err = client
        .list_parts(&ListPartsRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id: upload_id.clone(),
            ..Default::default()
        })
        .await
        .expect_err("list_parts after abort should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchUpload");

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
            bucket: bucket.clone(),
            key: "no-such-key.txt".to_string(),
            upload_id: "nonexistent-upload-id".to_string(),
            ..Default::default()
        })
        .await
        .expect_err("abort of nonexistent upload should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchUpload");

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
            bucket: bucket.clone(),
            prefix: Some("test-oss-object/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_multipart_uploads failed");
    assert_eq!(listed.common.status, http::StatusCode::OK);
    assert_eq!(listed.bucket.as_deref(), Some(bucket.as_str()));
    let found = listed
        .uploads
        .iter()
        .find(|u| u.upload_id == upload_id)
        .expect("initiated upload not listed");
    assert_eq!(found.key, key);

    // Cleanup the ongoing upload, then the bucket.
    client
        .abort_multipart_upload(&AbortMultipartUploadRequest {
            bucket: bucket.clone(),
            key: key.clone(),
            upload_id,
            ..Default::default()
        })
        .await
        .expect("abort_multipart_upload failed");
    delete_bucket(&client, &bucket).await;
}
