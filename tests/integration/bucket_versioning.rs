// Integration tests for bucket versioning operations: PutBucketVersioning,
// GetBucketVersioning, ListObjectVersions.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    DeleteObjectRequest, GetBucketVersioningRequest, ListObjectVersionsRequest,
    PutBucketVersioningRequest, VersioningConfiguration,
};

async fn set_versioning(client: &Client, bucket: &str, status: &str) {
    let result = client
        .put_bucket_versioning(&PutBucketVersioningRequest {
            bucket: Some(bucket.to_string()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some(status.to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_bucket_versioning failed");
    assert_eq!(result.status(), 200);
}

async fn versioning_state(client: &Client, bucket: &str) -> String {
    let result = client
        .get_bucket_versioning(&GetBucketVersioningRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_versioning failed");
    assert_eq!(result.status(), 200);
    result.versioning_status().to_string()
}

/// Waits until a versioning change is readable. The successful PUT does not
/// guarantee that the very next GET already reports the new state, so tests
/// poll before depending on it.
async fn wait_versioning_state(client: &Client, bucket: &str, expected: &str) {
    for _ in 0..20 {
        if versioning_state(client, bucket).await == expected {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("versioning state of {bucket} never became {expected}");
}

/// Deletes every object version and delete marker, which a versioned bucket
/// needs before it can be removed.
async fn purge_versions(client: &Client, bucket: &str) {
    let mut key_marker = String::new();
    let mut version_id_marker = String::new();
    loop {
        let result = client
            .list_object_versions(&ListObjectVersionsRequest {
                bucket: Some(bucket.to_string()),
                key_marker: (!key_marker.is_empty()).then(|| key_marker.clone()),
                version_id_marker: (!version_id_marker.is_empty())
                    .then(|| version_id_marker.clone()),
                ..Default::default()
            })
            .await
            .expect("list_object_versions failed");

        for version in result.versions() {
            delete_version(
                client,
                bucket,
                version.key.as_deref(),
                version.version_id.as_deref(),
            )
            .await;
        }
        for marker in result.delete_markers() {
            delete_version(
                client,
                bucket,
                marker.key.as_deref(),
                marker.version_id.as_deref(),
            )
            .await;
        }

        if !result.is_truncated() {
            break;
        }
        key_marker = result.next_key_marker().to_string();
        version_id_marker = result.next_version_id_marker().to_string();
    }
}

async fn delete_version(
    client: &Client,
    bucket: &str,
    key: Option<&str>,
    version_id: Option<&str>,
) {
    let result = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.unwrap_or_default().to_string()),
            version_id: version_id.map(str::to_string),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert!(result.status() == 204 || result.status() == 200);
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_versioning() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A freshly created bucket carries no versioning configuration.
    assert_eq!(versioning_state(&client, &bucket).await, "");

    set_versioning(&client, &bucket, "Enabled").await;
    wait_versioning_state(&client, &bucket, "Enabled").await;

    set_versioning(&client, &bucket, "Suspended").await;
    wait_versioning_state(&client, &bucket, "Suspended").await;

    // The parsed container is exposed as well as the collapsed shortcut.
    let result = client
        .get_bucket_versioning(&GetBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_versioning failed");
    assert_eq!(
        result
            .versioning_configuration
            .as_ref()
            .and_then(|config| config.status.as_deref()),
        Some("Suspended")
    );

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_object_versions() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("versions");

    create_bucket(&client, &bucket).await;
    set_versioning(&client, &bucket, "Enabled").await;
    wait_versioning_state(&client, &bucket, "Enabled").await;

    put_text(&client, &bucket, &key, "one").await;
    put_text(&client, &bucket, &key, "two").await;
    // Deleting a versioned object leaves a delete marker instead of removing it.
    let deleted = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(deleted.status(), 204);
    assert!(!deleted.version_id().is_empty());

    let result = client
        .list_object_versions(&ListObjectVersionsRequest {
            bucket: Some(bucket.clone()),
            prefix: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("list_object_versions failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.name(), bucket);
    // The prefix comes back decoded even though url encoding was requested.
    assert_eq!(result.prefix(), key);
    assert_eq!(result.encoding_type(), "url");
    assert!(!result.is_truncated());
    // max-keys was left unset, so this is the service-side limit.
    assert!(result.max_keys() > 0);

    assert_eq!(result.versions().len(), 2);
    let mut version_ids = Vec::new();
    for version in result.versions() {
        assert_eq!(version.key.as_deref(), Some(key.as_str()));
        assert_eq!(version.size, Some(3));
        assert_eq!(version.storage_class.as_deref(), Some("Standard"));
        assert!(!version.etag.as_deref().unwrap_or_default().is_empty());
        assert!(version.last_modified.is_some());
        assert!(!version.version_id.as_deref().unwrap_or_default().is_empty());
        version_ids.push(version.version_id.clone());
    }
    assert_ne!(version_ids[0], version_ids[1]);

    assert_eq!(result.delete_markers().len(), 1);
    let marker = &result.delete_markers()[0];
    assert_eq!(marker.key.as_deref(), Some(key.as_str()));
    assert_eq!(marker.version_id.as_deref(), Some(deleted.version_id()));
    assert_eq!(marker.is_latest, Some(true));
    assert!(marker.last_modified.is_some());

    // The delete marker is the current version, so no object version is latest.
    assert_eq!(
        result
            .versions()
            .iter()
            .filter(|version| version.is_latest == Some(true))
            .count(),
        0
    );

    purge_versions(&client, &bucket).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_object_versions_pagination_and_delimiter() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let prefix = unique_key("page");

    create_bucket(&client, &bucket).await;
    set_versioning(&client, &bucket, "Enabled").await;
    wait_versioning_state(&client, &bucket, "Enabled").await;

    for name in ["a.txt", "b.txt", "c.txt"] {
        put_text(&client, &bucket, &format!("{prefix}/{name}"), name).await;
    }

    // A delimiter groups the three keys under the prefix into one common prefix.
    let result = client
        .list_object_versions(&ListObjectVersionsRequest {
            bucket: Some(bucket.clone()),
            prefix: Some(prefix.clone()),
            delimiter: Some("/".to_string()),
            ..Default::default()
        })
        .await
        .expect("list_object_versions failed");
    assert_eq!(result.delimiter(), "/");
    assert!(result.versions().is_empty());
    assert_eq!(result.common_prefixes().len(), 1);
    assert_eq!(
        result.common_prefixes()[0].prefix.as_deref(),
        Some(format!("{prefix}/").as_str())
    );

    // One entry per page, walked with the returned markers.
    let mut listed = Vec::new();
    let mut key_marker = String::new();
    let mut pages = 0;
    loop {
        let result = client
            .list_object_versions(&ListObjectVersionsRequest {
                bucket: Some(bucket.clone()),
                prefix: Some(prefix.clone()),
                max_keys: Some(1),
                key_marker: (!key_marker.is_empty()).then(|| key_marker.clone()),
                ..Default::default()
            })
            .await
            .expect("list_object_versions failed");
        pages += 1;
        assert_eq!(result.max_keys(), 1);
        assert_eq!(result.versions().len(), 1);
        listed.push(result.versions()[0].key.clone().unwrap_or_default());
        if !result.is_truncated() {
            break;
        }
        key_marker = result.next_key_marker().to_string();
        assert!(!key_marker.is_empty());
        assert!(pages < 10, "the listing never finished");
    }

    assert_eq!(pages, 3);
    assert_eq!(
        listed,
        vec![
            format!("{prefix}/a.txt"),
            format!("{prefix}/b.txt"),
            format!("{prefix}/c.txt")
        ]
    );

    purge_versions(&client, &bucket).await;
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_list_object_versions_nonexistent_bucket() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .list_object_versions(&ListObjectVersionsRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("listing versions of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_versioning_invalid_status() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .put_bucket_versioning(&PutBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some("NotAStatus".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect_err("an invalid versioning status should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 400);
    assert!(!e.error_code().is_empty());

    // The rejected request left the bucket unversioned.
    assert_eq!(versioning_state(&client, &bucket).await, "");
    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_get_bucket_versioning_invalid_credentials() {
    let cfg = env_config_or_skip!();
    let good_client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&good_client, &bucket).await;

    let bad_client = make_client(&cfg, "invalid-access-key-id", "invalid-access-key-secret");
    let err = bad_client
        .get_bucket_versioning(&GetBucketVersioningRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("get_bucket_versioning with invalid credentials should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 403);
    assert_eq!(e.error_code(), "InvalidAccessKeyId");

    delete_bucket(&good_client, &bucket).await;
}
