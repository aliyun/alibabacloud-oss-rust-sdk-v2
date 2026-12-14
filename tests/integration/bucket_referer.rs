// Integration tests for bucket referer operations: PutBucketReferer,
// GetBucketReferer.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    GetBucketRefererRequest, GetBucketRefererResult, PutBucketRefererRequest, RefererBlacklist,
    RefererConfiguration, RefererList,
};

async fn put_referer(client: &Client, bucket: &str, config: RefererConfiguration) {
    let result = client
        .put_bucket_referer(&PutBucketRefererRequest {
            bucket: Some(bucket.to_string()),
            referer_configuration: Some(config),
            ..Default::default()
        })
        .await
        .expect("put_bucket_referer failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the referer configuration of `bucket`.
async fn get_referer(client: &Client, bucket: &str) -> GetBucketRefererResult {
    let result = client
        .get_bucket_referer(&GetBucketRefererRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_referer failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
}

/// Waits until the whitelist holds `count` addresses, so a test never reads a
/// configuration the previous PUT has not published yet.
async fn wait_referer(client: &Client, bucket: &str, count: usize) -> GetBucketRefererResult {
    for _ in 0..20 {
        let result = get_referer(client, bucket).await;
        let published = result
            .referer_configuration
            .as_ref()
            .and_then(|config| config.referer_list.as_ref())
            .is_some_and(|list| list.referers.len() == count);
        if published {
            return result;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the referer configuration of {bucket} never showed {count} addresses");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_bucket_referer() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_referer(
        &client,
        &bucket,
        RefererConfiguration {
            allow_empty_referer: Some(false),
            allow_truncate_query_string: Some(true),
            truncate_path: Some(true),
            referer_list: Some(RefererList {
                referers: vec![
                    "http://www.aliyun.com".to_string(),
                    "https://www.?.aliyuncs.com".to_string(),
                ],
            }),
            referer_blacklist: Some(RefererBlacklist {
                referers: vec!["http://www.refuse.com".to_string()],
            }),
        },
    )
    .await;

    let result = wait_referer(&client, &bucket, 2).await;
    let config = result
        .referer_configuration
        .as_ref()
        .expect("a configuration body");
    assert_eq!(config.allow_empty_referer, Some(false));
    assert_eq!(config.allow_truncate_query_string, Some(true));
    assert_eq!(config.truncate_path, Some(true));
    assert_eq!(
        config.referer_list.as_ref().expect("a whitelist").referers,
        vec![
            "http://www.aliyun.com".to_string(),
            "https://www.?.aliyuncs.com".to_string()
        ]
    );
    assert_eq!(
        config
            .referer_blacklist
            .as_ref()
            .expect("a blacklist")
            .referers,
        vec!["http://www.refuse.com".to_string()]
    );

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_referer_overwrites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_referer(
        &client,
        &bucket,
        RefererConfiguration {
            allow_empty_referer: Some(false),
            referer_list: Some(RefererList {
                referers: vec![
                    "http://www.aliyun.com".to_string(),
                    "https://www.aliyun.com".to_string(),
                ],
            }),
            referer_blacklist: Some(RefererBlacklist {
                referers: vec!["http://www.refuse.com".to_string()],
            }),
            ..Default::default()
        },
    )
    .await;
    wait_referer(&client, &bucket, 2).await;

    // The whole configuration is replaced, not merged into the previous one.
    put_referer(
        &client,
        &bucket,
        RefererConfiguration {
            allow_empty_referer: Some(true),
            referer_list: Some(RefererList {
                referers: vec!["http://www.taobao.com".to_string()],
            }),
            ..Default::default()
        },
    )
    .await;

    let result = wait_referer(&client, &bucket, 1).await;
    let config = result
        .referer_configuration
        .as_ref()
        .expect("a configuration body");
    assert_eq!(config.allow_empty_referer, Some(true));
    assert_eq!(
        config.referer_list.as_ref().expect("a whitelist").referers,
        vec!["http://www.taobao.com".to_string()]
    );
    assert!(
        config
            .referer_blacklist
            .as_ref()
            .is_none_or(|black| black.referers.is_empty()),
        "the replaced blacklist is no longer reported"
    );

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `referer` subresource, which only lands in the
/// canonicalized resource when the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_referer_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_referer(
        &client,
        &bucket,
        RefererConfiguration {
            allow_empty_referer: Some(false),
            referer_list: Some(RefererList {
                referers: vec!["http://www.aliyun.com".to_string()],
            }),
            ..Default::default()
        },
    )
    .await;

    let result = wait_referer(&client, &bucket, 1).await;
    let config = result
        .referer_configuration
        .as_ref()
        .expect("a configuration body");
    assert_eq!(config.allow_empty_referer, Some(false));

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_referer_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_referer(&PutBucketRefererRequest {
            bucket: Some(bucket.clone()),
            referer_configuration: Some(RefererConfiguration {
                allow_empty_referer: Some(false),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_referer(&GetBucketRefererRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
