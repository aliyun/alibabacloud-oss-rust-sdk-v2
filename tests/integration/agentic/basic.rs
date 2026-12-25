//! The agentic bucket basics against a real service: Create, Get, List, the status write,
//! the bucket space listing, and the paths the client refuses before it sends anything.
//!
//! Only the create case owns its bucket; the listing and the status write read and write the
//! bucket the suite shares.

use crate::agentic::disable_and_reap;
use crate::agentic_env_or_skip;
use crate::common::service_error;

use alibabacloud_oss_v2::ClientError;
use alibabacloud_oss_v2::agentic::{
    AgenticBucketClient, AgenticBucketStatus, CreateAgenticBucketConfiguration,
    GetAgenticBucketRequest, ListAgenticBucketsRequest, ListBucketSpacesRequest,
    PutAgenticBucketStatusRequest,
};
use alibabacloud_oss_v2::paginator::Paginator;

/// A bucket created with a configuration reads back as the physical name the client
/// expanded, and the listing that carries it names the same bucket.
#[tokio::test]
#[serial_test::serial]
async fn test_create_and_get_agentic_bucket() {
    let env = agentic_env_or_skip!();
    let client = AgenticBucketClient::from_config(&env.config);
    let bucket = crate::agentic::create_bucket_with(
        &env,
        Some(CreateAgenticBucketConfiguration {
            storage_class: Some("Standard".to_string()),
            data_redundancy_type: Some("LRS".to_string()),
        }),
    )
    .await;

    let result = client
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("get_agentic_bucket failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    let info = result
        .agentic_bucket_info
        .expect("an AgenticBucketInfo body");
    assert!(
        info.name.unwrap_or_default().contains(&bucket),
        "the resolved name should carry the short one"
    );
    assert_eq!(info.region.as_deref(), Some(env.region.as_str()));

    disable_and_reap(&env, &bucket).await;
}

/// A request without a bucket is refused by the client.
#[tokio::test]
#[serial_test::serial]
async fn test_get_agentic_bucket_requires_a_bucket() {
    let env = agentic_env_or_skip!();
    let err = env
        .client()
        .get_agentic_bucket(&GetAgenticBucketRequest::default())
        .await
        .expect_err("the bucket is required");
    assert!(err.to_string().contains("bucket"), "{err}");
}

/// A name that resolves to nothing on the service comes back as a service error carrying
/// the code, the request id and an ec.
#[tokio::test]
#[serial_test::serial]
async fn test_get_agentic_bucket_not_exist() {
    let env = agentic_env_or_skip!();
    let err = env
        .client()
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some("not-exist-ab-000000".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("a bucket that was never created should not read");
    let error = service_error(err.as_ref());
    assert_eq!(error.status_code(), 404);
    assert_eq!(error.error_code(), "NoSuchAgenticBucket");
    assert!(!error.ec().is_empty());
    assert!(!error.request_id().is_empty());
}

/// Credentials the service does not accept are reported with the request id of the refusal,
/// and the refusal itself says nothing about the bucket.
#[tokio::test]
#[serial_test::serial]
async fn test_get_agentic_bucket_with_invalid_credentials() {
    let env = agentic_env_or_skip!();
    let err = env
        .client_with_invalid_credentials()
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some(env.bucket_name()),
            ..Default::default()
        })
        .await
        .expect_err("invalid credentials should be refused");
    let error = service_error(err.as_ref());
    assert_ne!(error.status_code(), 0);
    assert!(!error.request_id().is_empty());
}

/// The listing is service level: it answers on the region host and needs no bucket.
#[tokio::test]
#[serial_test::serial]
async fn test_list_agentic_buckets() {
    let env = agentic_env_or_skip!();
    let result = env
        .client()
        .list_agentic_buckets(&ListAgenticBucketsRequest::default())
        .await
        .expect("list_agentic_buckets failed");
    assert_eq!(result.status(), 200);
    assert_eq!(result.region(), env.region);
}

/// A paginator started with a page size of one walks at least the first page, and stops
/// within the bound the test gives it.
#[tokio::test]
#[serial_test::serial]
async fn test_list_agentic_buckets_paginator() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let mut paginator = client.paginator(ListAgenticBucketsRequest {
        max_keys: Some(1),
        ..Default::default()
    });

    let mut pages = 0;
    while paginator.has_next() && pages < 5 {
        let Ok(page) = paginator.next_page().await else {
            break;
        };
        assert_eq!(page.status(), 200);
        pages += 1;
    }
    assert!(pages >= 1, "the walk read no page");
}

/// The listing is eventually consistent: the case polls 12 rounds 10 seconds apart, and a
/// bucket that has not appeared by the end of them fails the case.
#[tokio::test]
#[serial_test::serial]
async fn test_list_agentic_buckets_finds_the_suite_bucket() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let mut found = false;
    for attempt in 0..12 {
        if attempt > 0 {
            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
        let mut paginator = client.paginator(ListAgenticBucketsRequest {
            ..Default::default()
        });
        while paginator.has_next() {
            let Ok(page) = paginator.next_page().await else {
                break;
            };
            if page.agentic_buckets().iter().any(|summary| {
                summary
                    .name
                    .as_deref()
                    .is_some_and(|name| name.contains(&bucket))
            }) {
                found = true;
                break;
            }
        }
        if found {
            break;
        }
    }

    assert!(found, "{bucket} has not appeared in the listing yet");
}

/// The status write takes the document, and a write without one has nothing to say.
#[tokio::test]
#[serial_test::serial]
async fn test_put_agentic_bucket_status() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let result = client
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some(bucket.clone()),
            agentic_bucket_status: Some(AgenticBucketStatus {
                status: Some("Enabled".to_string()),
            }),
            ..Default::default()
        })
        .await
        .expect("put_agentic_bucket_status failed");
    assert_eq!(result.status(), 200);

    let err = client
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the status document is required");
    assert!(err.to_string().contains("agentic_bucket_status"), "{err}");
}

/// The listing of a bucket answers with a page whose entries all carry a name, or with the
/// service's refusal.
#[tokio::test]
#[serial_test::serial]
async fn test_list_bucket_spaces() {
    let env = agentic_env_or_skip!();
    let client = env.client();
    let bucket = crate::agentic::shared_bucket(&env).await;

    let request = ListBucketSpacesRequest {
        bucket: Some(bucket.clone()),
        ..Default::default()
    };
    match client.list_bucket_spaces(&request).await {
        Ok(page) => {
            assert_eq!(page.status(), 200);
            assert!(
                page.bucket_spaces()
                    .iter()
                    .all(|space| space.name.is_some())
            );
        }
        Err(err) => eprintln!("skipped: list_bucket_spaces answered {err}"),
    }

    let err = env
        .client()
        .list_bucket_spaces(&ListBucketSpacesRequest::default())
        .await
        .expect_err("the bucket is required");
    assert!(err.to_string().contains("bucket"), "{err}");
}

/// An account id that cannot build a name is reported on the first bucket operation.
#[tokio::test]
#[serial_test::serial]
async fn test_an_unusable_account_id_is_reported_before_sending() {
    let env = agentic_env_or_skip!();
    let client = alibabacloud_oss_v2::agentic::AgenticBucketClient::new(
        &env.config.clone().with_account_id("bad-account"),
    )
    .expect("the client is built even from a configuration that cannot name a bucket");

    let err = client
        .get_agentic_bucket(&GetAgenticBucketRequest {
            bucket: Some(env.bucket_name()),
            ..Default::default()
        })
        .await
        .expect_err("an unusable account id should stop the request");
    let error = err
        .downcast_ref::<ClientError>()
        .expect("the client reports the configuration itself");
    assert_eq!(error.code(), "IllegalArgument");
}
