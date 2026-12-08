// Integration tests for ListObjectsV2: prefix filtering, delimiter grouping,
// pagination and empty-bucket listing.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectRequest;
use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;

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
