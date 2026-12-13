// Integration tests for the paginators: the page cursors of ListObjects,
// ListObjectsV2, ListObjectVersions, ListParts, ListMultipartUploads and
// ListBuckets, driven through a real endpoint.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    InitiateMultipartUploadRequest, ListBucketsRequest, ListMultipartUploadsRequest,
    ListObjectVersionsRequest, ListObjectsRequest, ListObjectsV2Request, ListPartsRequest,
    UploadPartRequest,
};
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;
use bytes::Bytes;
use futures_util::TryStreamExt;

/// Starts an upload and uploads `parts` parts of 100 KiB each, returning the id.
async fn upload_parts(client: &Client, bucket: &str, key: &str, parts: i32) -> String {
    let initiated = client
        .initiate_multipart_upload(&InitiateMultipartUploadRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            ..Default::default()
        })
        .await
        .expect("initiate_multipart_upload failed");
    assert_eq!(initiated.status(), 200);
    let upload_id = initiated.upload_id().to_string();

    // 100 KiB is the smallest part the service accepts besides the last one.
    for number in 1..=parts {
        let result = client
            .upload_part(&UploadPartRequest {
                bucket: Some(bucket.to_string()),
                key: Some(key.to_string()),
                upload_id: Some(upload_id.clone()),
                part_number: Some(number),
                body: Some(RequestBody::from_bytes(Bytes::from(vec![b'a'; 100 * 1024]))),
                ..Default::default()
            })
            .await
            .expect("upload_part failed");
        assert_eq!(result.status(), 200);
    }

    upload_id
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_objects_paginator_walks_the_marker() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // One key holds a space and a plus, which the service reports escaped.
    let keys = ["pag/a.txt", "pag/b c+d.txt", "pag/c.txt"];
    for key in keys {
        put_text(&client, &bucket, key, "x").await;
    }

    let mut paginator = client.paginator(ListObjectsRequest {
        bucket: Some(bucket.clone()),
        prefix: Some("pag/".to_string()),
        max_keys: Some(1),
        ..Default::default()
    });

    // One key per request, so the marker has to carry the walk along.
    let mut keys_seen: Vec<String> = Vec::new();
    while paginator.has_next() {
        let page = paginator.next_page().await.expect("page read failed");
        assert_eq!(page.max_keys(), 1);
        keys_seen.extend(page.contents().iter().filter_map(|o| o.key.clone()));
    }
    keys_seen.sort();
    assert_eq!(keys_seen, keys);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_objects_v2_paginator_streams_the_pages() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for i in 0..3 {
        put_text(&client, &bucket, &format!("v2page/{i}.txt"), "x").await;
    }

    let mut paginator = client.paginator(ListObjectsV2Request {
        bucket: Some(bucket.clone()),
        prefix: Some("v2page/".to_string()),
        max_keys: Some(1),
        ..Default::default()
    });

    // The stream form reaches the same keys, and asks for one key per request.
    let mut keys: Vec<String> = Vec::new();
    let mut stream = paginator.stream();
    while let Some(page) = stream.try_next().await.expect("stream page failed") {
        assert_eq!(page.max_keys(), 1);
        keys.extend(
            page.contents()
                .iter()
                .filter_map(|object| object.key.clone()),
        );
    }
    drop(stream);

    keys.sort();
    assert_eq!(keys, vec!["v2page/0.txt", "v2page/1.txt", "v2page/2.txt"]);

    // The walk ended, so the paginator reports the end too.
    assert!(!paginator.has_next());

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_object_versions_paginator_walks_both_markers() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for i in 0..3 {
        put_text(&client, &bucket, &format!("ver/{i}.txt"), "x").await;
    }

    let mut paginator = client.paginator(ListObjectVersionsRequest {
        bucket: Some(bucket.clone()),
        prefix: Some("ver/".to_string()),
        max_keys: Some(1),
        ..Default::default()
    });

    // One page at a time, so the key marker and the version id marker both move.
    let mut pages = 0usize;
    let mut keys: Vec<String> = Vec::new();
    while paginator.has_next() {
        let page = paginator.next_page().await.expect("page read failed");
        pages += 1;
        assert_eq!(page.max_keys(), 1);
        keys.extend(
            page.versions()
                .iter()
                .filter_map(|version| version.key.clone()),
        );
        if page.is_truncated() {
            assert!(!page.next_key_marker().is_empty(), "key marker missing");
            assert!(
                !page.next_version_id_marker().is_empty(),
                "version id marker missing"
            );
        }
    }

    assert_eq!(pages, 3);
    keys.sort();
    assert_eq!(keys, vec!["ver/0.txt", "ver/1.txt", "ver/2.txt"]);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_parts_paginator_walks_the_parts() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("parts-paginator");

    create_bucket(&client, &bucket).await;
    let upload_id = upload_parts(&client, &bucket, &key, 3).await;

    let mut paginator = client.paginator(ListPartsRequest {
        bucket: Some(bucket.clone()),
        key: Some(key.clone()),
        upload_id: Some(upload_id.clone()),
        max_parts: Some(1),
        ..Default::default()
    });

    let mut numbers = Vec::new();
    while paginator.has_next() {
        let page = paginator.next_page().await.expect("page read failed");
        assert_eq!(page.max_parts(), 1);
        numbers.extend(page.parts().iter().filter_map(|part| part.part_number));
    }
    assert_eq!(numbers, vec![1, 2, 3]);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_multipart_uploads_paginator_walks_the_uploads() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let first = unique_key("uploads-paginator-a");
    let second = unique_key("uploads-paginator-b");
    upload_parts(&client, &bucket, &first, 1).await;
    upload_parts(&client, &bucket, &second, 1).await;

    let mut paginator = client.paginator(ListMultipartUploadsRequest {
        bucket: Some(bucket.clone()),
        prefix: Some("test-oss-object/uploads-paginator".to_string()),
        max_uploads: Some(1),
        ..Default::default()
    });

    let mut keys = Vec::new();
    while paginator.has_next() {
        let page = paginator.next_page().await.expect("page read failed");
        assert_eq!(page.max_uploads(), 1);
        keys.extend(
            page.uploads()
                .iter()
                .filter_map(|upload| upload.key.clone()),
        );
    }
    keys.sort();
    assert_eq!(keys, vec![first, second]);

    // delete_bucket aborts the uploads that keep the bucket alive.
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_buckets_paginator_reaches_the_bucket() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // The bucket name is unique, so it is the only one the prefix can match.
    let mut paginator = client.paginator(ListBucketsRequest {
        prefix: Some(bucket.clone()),
        max_keys: Some(1),
        ..Default::default()
    });

    let mut pages = 0usize;
    let mut names = Vec::new();
    while paginator.has_next() {
        let page = paginator.next_page().await.expect("page read failed");
        assert_eq!(page.status(), 200);
        // The service does not echo MaxKeys here, so the walk is checked through
        // the names it returns: only this bucket can match the prefix.
        for entry in page.buckets() {
            assert!(
                entry
                    .name
                    .as_deref()
                    .is_some_and(|name| name.starts_with(&bucket))
            );
        }
        pages += 1;
        names.extend(page.buckets().iter().filter_map(|b| b.name.clone()));
    }
    assert_eq!(pages, 1);
    assert_eq!(names, vec![bucket.clone()]);

    delete_bucket(&client, &bucket).await;
}
