// Integration tests for object tagging operations: PutObjectTagging,
// GetObjectTagging, DeleteObjectTagging.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteObjectRequest, DeleteObjectTaggingRequest, GetObjectTaggingRequest,
    PutObjectTaggingRequest, Tag, TagSet, Tagging,
};

fn tags(pairs: &[(&str, &str)]) -> Tagging {
    Tagging {
        tag_set: Some(TagSet {
            tags: pairs
                .iter()
                .map(|(key, value)| Tag {
                    key: Some((*key).to_string()),
                    value: Some((*value).to_string()),
                })
                .collect(),
        }),
    }
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_object_tagging() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("tagging");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "tagging test").await;

    // A freshly written object carries no tags.
    let result = client
        .get_object_tagging(&GetObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_tagging failed");
    assert_eq!(result.status(), 200);
    assert!(result.tags().is_empty());

    // The body replaces the whole tag set, including an empty value.
    let put = client
        .put_object_tagging(&PutObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            tagging: Some(tags(&[("k1", "v1"), ("k2", "")])),
            ..Default::default()
        })
        .await
        .expect("put_object_tagging failed");
    assert_eq!(put.status(), 200);

    let result = client
        .get_object_tagging(&GetObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_tagging failed");
    assert_eq!(result.tags().len(), 2);
    assert_eq!(result.tags()[0].key.as_deref(), Some("k1"));
    assert_eq!(result.tags()[0].value.as_deref(), Some("v1"));
    assert_eq!(result.tags()[1].key.as_deref(), Some("k2"));
    assert_eq!(result.tags()[1].value.as_deref(), Some(""));

    // A second write replaces the set instead of extending it.
    client
        .put_object_tagging(&PutObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            tagging: Some(tags(&[("only", "one")])),
            ..Default::default()
        })
        .await
        .expect("put_object_tagging failed");
    let result = client
        .get_object_tagging(&GetObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_tagging failed");
    assert_eq!(result.tags().len(), 1);
    assert_eq!(result.tags()[0].key.as_deref(), Some("only"));

    let deleted = client
        .delete_object_tagging(&DeleteObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object_tagging failed");
    assert_eq!(deleted.status(), 204);

    let result = client
        .get_object_tagging(&GetObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("get_object_tagging failed");
    assert!(result.tags().is_empty());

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

/// Deleting the tags of an object that has none is not an error.
#[tokio::test]
#[serial_test::serial]
async fn test_delete_object_tagging_without_tags() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("untagged");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "no tags").await;

    let result = client
        .delete_object_tagging(&DeleteObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object_tagging failed");
    assert_eq!(result.status(), 204);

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
async fn test_get_object_tagging_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .get_object_tagging(&GetObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("get_object_tagging for a missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_object_tagging_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .put_object_tagging(&PutObjectTaggingRequest {
            bucket: Some(bucket.clone()),
            key: Some("no-such-key.txt".to_string()),
            tagging: Some(tags(&[("k1", "v1")])),
            ..Default::default()
        })
        .await
        .expect_err("put_object_tagging with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}
