// Integration tests for the object listings: ListObjects (V1) and
// ListObjectsV2, covering prefix filtering, delimiter grouping, pagination and
// empty-bucket listing.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteObjectRequest, ListObjectsRequest, ListObjectsV2Request,
};

#[tokio::test]
#[serial_test::serial]
async fn test_list_objects_prefix_and_delimiter() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let content = "list objects v1 test content";
    for key in ["v1dir/a.txt", "v1dir/b.txt", "v1root.txt"] {
        put_text(&client, &bucket, key, content).await;
    }

    // Prefix filtering returns exactly the objects under v1dir/.
    let result = client
        .list_objects(&ListObjectsRequest {
            bucket: Some(bucket.clone()),
            prefix: Some("v1dir/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_objects failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.name(), bucket);
    assert_eq!(result.prefix(), "v1dir/");
    assert_eq!(result.marker(), "");
    // The SDK asks for url encoding and decodes the key-bearing values again.
    assert_eq!(result.encoding_type(), "url");
    assert!(!result.is_truncated());
    assert_eq!(result.contents().len(), 2);
    let mut keys: Vec<&str> = result
        .contents()
        .iter()
        .map(|o| o.key.as_deref().unwrap())
        .collect();
    keys.sort();
    assert_eq!(keys, vec!["v1dir/a.txt", "v1dir/b.txt"]);
    for object in result.contents() {
        assert_eq!(object.size, Some(content.len() as i64));
        assert_eq!(object.storage_class.as_deref(), Some("Standard"));
        assert!(object.last_modified.is_some());
    }

    // Delimiter grouping surfaces v1dir/ as a common prefix.
    let result = client
        .list_objects(&ListObjectsRequest {
            bucket: Some(bucket.clone()),
            delimiter: Some("/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_objects with delimiter failed");
    assert_eq!(result.delimiter(), "/");
    assert!(
        result
            .common_prefixes()
            .iter()
            .any(|p| p.prefix.as_deref() == Some("v1dir/"))
    );
    assert!(
        result
            .contents()
            .iter()
            .any(|o| o.key.as_deref() == Some("v1root.txt"))
    );

    for key in ["v1dir/a.txt", "v1dir/b.txt", "v1root.txt"] {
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
async fn test_list_objects_pagination() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for i in 0..3 {
        put_text(&client, &bucket, &format!("v1page/{i}.txt"), "x").await;
    }

    // First page: one key, truncated, and the marker echoes what was requested.
    let first = client
        .list_objects(&ListObjectsRequest {
            bucket: Some(bucket.clone()),
            prefix: Some("v1page/".to_string()),
            max_keys: Some(1),
            ..Default::default()
        })
        .await
        .expect("list_objects page 1 failed");
    assert_eq!(first.contents().len(), 1);
    assert_eq!(first.max_keys(), 1);
    assert!(first.is_truncated());
    let next_marker = first.next_marker().to_string();
    assert!(!next_marker.is_empty(), "next marker missing");

    // Second page continues after the marker and reports it back.
    let second = client
        .list_objects(&ListObjectsRequest {
            bucket: Some(bucket.clone()),
            prefix: Some("v1page/".to_string()),
            marker: Some(next_marker.clone()),
            ..Default::default()
        })
        .await
        .expect("list_objects page 2 failed");
    assert_eq!(second.marker(), next_marker);
    assert_eq!(second.contents().len(), 2);
    assert!(!second.is_truncated());

    for i in 0..3 {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(format!("v1page/{i}.txt")),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_objects_empty_bucket() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let result = client
        .list_objects(&ListObjectsRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_objects failed");
    assert_eq!(result.status(), 200);
    assert!(result.contents().is_empty());
    assert!(result.common_prefixes().is_empty());
    assert_eq!(result.max_keys(), 100);
    assert!(!result.is_truncated());

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_objects_v2_prefix_and_delimiter() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let content = "list objects v2 test content";
    for key in ["dir/a.txt", "dir/b.txt", "root.txt"] {
        put_text(&client, &bucket, key, content).await;
    }

    // Prefix filtering returns exactly the objects under dir/.
    let result = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            prefix: Some("dir/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.name(), bucket);
    assert_eq!(result.contents().len(), 2);
    let mut keys: Vec<&str> = result
        .contents()
        .iter()
        .map(|o| o.key.as_deref().unwrap())
        .collect();
    keys.sort();
    assert_eq!(keys, vec!["dir/a.txt", "dir/b.txt"]);
    for object in result.contents() {
        assert_eq!(object.size, Some(content.len() as i64));
    }

    // Delimiter grouping surfaces dir/ as a common prefix.
    let result = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            delimiter: Some("/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 with delimiter failed");
    assert!(
        result
            .common_prefixes()
            .iter()
            .any(|p| p.prefix.as_deref() == Some("dir/"))
    );
    assert!(
        result
            .contents()
            .iter()
            .any(|o| o.key.as_deref() == Some("root.txt"))
    );

    for key in ["dir/a.txt", "dir/b.txt", "root.txt"] {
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
async fn test_list_objects_v2_pagination() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    for i in 0..3 {
        put_text(&client, &bucket, &format!("page/{}.txt", i), "x").await;
    }

    // First page: one key, truncated, with a continuation token.
    let first = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            max_keys: Some(1),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 page 1 failed");
    assert_eq!(first.contents().len(), 1);
    assert!(first.is_truncated());
    let token = first.next_continuation_token().to_string();
    assert!(!token.is_empty(), "continuation token missing");

    // Second page continues after the token.
    let second = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            max_keys: Some(10),
            continuation_token: Some(token),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 page 2 failed");
    assert_eq!(second.contents().len(), 2);
    assert!(!second.is_truncated());

    for i in 0..3 {
        client
            .delete_object(&DeleteObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(format!("page/{}.txt", i)),
                ..Default::default()
            })
            .await
            .expect("delete_object failed");
    }
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_objects_v2_empty_bucket() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let result = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 failed");
    assert_eq!(result.status(), 200);
    assert!(result.contents().is_empty());
    assert_eq!(result.key_count(), 0);
    assert!(!result.is_truncated());

    delete_bucket(&client, &bucket).await;
}
