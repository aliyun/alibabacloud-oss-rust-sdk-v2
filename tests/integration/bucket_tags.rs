// Integration tests for the bucket tags operations: PutBucketTags, GetBucketTags and
// DeleteBucketTags, which manage the tags a bucket carries.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteBucketTagsRequest, GetBucketTagsRequest, PutBucketTagsRequest, Tag, TagSet, Tagging,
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

fn sorted(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    out.sort();
    out
}

/// Reads the tag set of `bucket`. The service reports the keys in lexicographic order,
/// so the comparison below sorts both sides rather than depending on that.
async fn read_tags(client: &Client, bucket: &str) -> Vec<(String, String)> {
    let result = client
        .get_bucket_tags(&GetBucketTagsRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_tags failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    let mut pairs: Vec<(String, String)> = result
        .tags()
        .iter()
        .map(|tag| {
            (
                tag.key.clone().unwrap_or_default(),
                tag.value.clone().unwrap_or_default(),
            )
        })
        .collect();
    pairs.sort();
    pairs
}

async fn put_tags(client: &Client, bucket: &str, tag_set: Tagging) {
    let result = client
        .put_bucket_tags(&PutBucketTagsRequest {
            bucket: Some(bucket.to_string()),
            tagging: Some(tag_set),
            ..Default::default()
        })
        .await
        .expect("put_bucket_tags failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Waits until the bucket reports `expected`, so a test never reads the tag set a
/// previous PUT has not published yet.
async fn wait_tags(client: &Client, bucket: &str, expected: &[(&str, &str)]) {
    let want = sorted(expected);
    for _ in 0..20 {
        if read_tags(client, bucket).await == want {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the tags of {bucket} never became {want:?}");
}

/// Deletes the tags of `bucket`. A `Some` list of keys removes only those tags, which is
/// what the `tagging` subresource carries as a value; `None` removes all of them.
async fn delete_tags(client: &Client, bucket: &str, keys: Option<&str>) {
    let mut request = DeleteBucketTagsRequest {
        bucket: Some(bucket.to_string()),
        ..Default::default()
    };
    if let Some(keys) = keys {
        request.set_parameter("tagging", keys);
    }
    let result = client
        .delete_bucket_tags(&request)
        .await
        .expect("delete_bucket_tags failed");
    // The service answers a successful DELETE with an empty 204.
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_bucket_tags() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket without tags is readable: the answer is a successful response carrying an
    // empty `<Tagging>` body rather than the 404 that logging or encryption report.
    assert!(read_tags(&client, &bucket).await.is_empty());

    put_tags(
        &client,
        &bucket,
        tags(&[("k1", "v1"), ("k2", "v2"), ("k3", "v3")]),
    )
    .await;
    wait_tags(
        &client,
        &bucket,
        &[("k1", "v1"), ("k2", "v2"), ("k3", "v3")],
    )
    .await;

    delete_tags(&client, &bucket, None).await;
    wait_tags(&client, &bucket, &[]).await;

    // Removing tags a bucket does not have is not an error.
    delete_tags(&client, &bucket, None).await;
    assert!(read_tags(&client, &bucket).await.is_empty());

    delete_bucket(&client, &bucket).await;
}

/// A second PUT writes the whole set: the tags the new body leaves out are gone rather
/// than kept alongside the new ones.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_tags_replaces_the_set() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_tags(&client, &bucket, tags(&[("a", "1"), ("b", "2")])).await;
    wait_tags(&client, &bucket, &[("a", "1"), ("b", "2")]).await;

    // A tag value may be empty, and an empty value reads back empty rather than absent.
    put_tags(&client, &bucket, tags(&[("b", ""), ("c", "3")])).await;
    wait_tags(&client, &bucket, &[("b", ""), ("c", "3")]).await;

    delete_bucket(&client, &bucket).await;
}

/// The subresource doubles as the list of keys to remove, so a DELETE whose `tagging`
/// carries keys leaves the tags it does not name in place.
#[tokio::test]
#[serial_test::serial]
async fn test_delete_bucket_tags_selects_keys() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;
    put_tags(
        &client,
        &bucket,
        tags(&[("k1", "v1"), ("k2", "v2"), ("k3", "v3")]),
    )
    .await;
    wait_tags(
        &client,
        &bucket,
        &[("k1", "v1"), ("k2", "v2"), ("k3", "v3")],
    )
    .await;

    delete_tags(&client, &bucket, Some("k1,k3")).await;
    wait_tags(&client, &bucket, &[("k2", "v2")]).await;

    // A key the bucket does not carry is nothing to remove, and the rest stays.
    delete_tags(&client, &bucket, Some("absent")).await;
    wait_tags(&client, &bucket, &[("k2", "v2")]).await;

    delete_bucket(&client, &bucket).await;
}

/// The SDK serializes the tag set it is given, and the service is the one that judges
/// it: a body without tags, a repeated key, a reserved or empty key, a key past the
/// documented length and a set past the count limit are each refused, and none of them
/// touches what the bucket already carries.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_tags_rejects_a_set_the_service_refuses() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let long_key = "k".repeat(65);

    create_bucket(&client, &bucket).await;
    put_tags(&client, &bucket, tags(&[("kept", "yes")])).await;
    wait_tags(&client, &bucket, &[("kept", "yes")]).await;

    let many: Vec<(String, String)> = (0..21)
        .map(|i| (format!("k{i}"), "v".to_string()))
        .collect();
    let many_tagging = Tagging {
        tag_set: Some(TagSet {
            tags: many
                .iter()
                .map(|(key, value)| Tag {
                    key: Some(key.clone()),
                    value: Some(value.clone()),
                })
                .collect(),
        }),
    };

    let refused: [(&str, Tagging); 7] = [
        // `<Tagging>` without a `<TagSet>`, and one with no tags in it.
        ("MalformedXML", Tagging::default()),
        (
            "MalformedXML",
            Tagging {
                tag_set: Some(TagSet { tags: vec![] }),
            },
        ),
        // The same key twice, which the service refuses rather than collapsing.
        ("RepeatedTags", tags(&[("d", "1"), ("d", "2")])),
        // A key in the namespace the service reserves for itself, either spelling.
        ("InvalidArgument", tags(&[("Aliyun:env", "v")])),
        ("InvalidArgument", tags(&[("aliyun:env", "v")])),
        // A key must be present, and a tag key holds at most 64 bytes.
        ("InvalidArgument", tags(&[("", "v")])),
        ("InvalidArgument", tags(&[(long_key.as_str(), "v")])),
    ];
    for (code, tag_set) in refused {
        let err = client
            .put_bucket_tags(&PutBucketTagsRequest {
                bucket: Some(bucket.clone()),
                tagging: Some(tag_set),
                ..Default::default()
            })
            .await
            .expect_err("the service should refuse this tag set");
        let e = service_error(err.as_ref());
        assert_eq!(e.status_code(), 400, "{code}");
        assert_eq!(e.error_code(), code);
    }

    // The count limit sits at 20 tags.
    let err = client
        .put_bucket_tags(&PutBucketTagsRequest {
            bucket: Some(bucket.clone()),
            tagging: Some(many_tagging),
            ..Default::default()
        })
        .await
        .expect_err("21 tags are past the limit");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert_eq!(e.error_code(), "TooManyTags");

    wait_tags(&client, &bucket, &[("kept", "yes")]).await;

    delete_bucket(&client, &bucket).await;
}

/// A key or value holding the characters XML reserves is escaped on the way out and
/// unescaped on the way back, so it reads verbatim.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_tags_round_trip_the_characters_xml_needs() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let pairs = [("k&1", "a<b>\"c\""), ("中文", "值")];
    put_tags(&client, &bucket, tags(&pairs)).await;
    wait_tags(&client, &bucket, &pairs).await;

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `tagging` subresource, including the list of keys a DELETE
/// selects, which only lands in the canonicalized resource when the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_tags_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_tags(
        &client,
        &bucket,
        tags(&[("k1", "v1"), ("k2", "v2"), ("k3", "v3")]),
    )
    .await;
    wait_tags(
        &client,
        &bucket,
        &[("k1", "v1"), ("k2", "v2"), ("k3", "v3")],
    )
    .await;

    delete_tags(&client, &bucket, Some("k1,k3")).await;
    wait_tags(&client, &bucket, &[("k2", "v2")]).await;

    delete_tags(&client, &bucket, None).await;
    wait_tags(&client, &bucket, &[]).await;

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_tags_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_tags(&PutBucketTagsRequest {
            bucket: Some(bucket.clone()),
            tagging: Some(tags(&[("k1", "v1")])),
            ..Default::default()
        })
        .await
        .expect_err("the tags of a missing bucket should not be writable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_tags(&GetBucketTagsRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the tags of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_bucket_tags(&DeleteBucketTagsRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the tags of a missing bucket should not be deletable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
