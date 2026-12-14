// Integration tests for bucket CORS operations: PutBucketCors, GetBucketCors,
// DeleteBucketCors, OptionObject.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    CORSConfiguration, CORSRule, DeleteBucketCorsRequest, GetBucketCorsRequest,
    OptionObjectRequest, PutBucketCorsRequest,
};

/// A rule carrying every element, so a round trip proves each one is serialized
/// and read back.
fn full_rule(origin: &str) -> CORSRule {
    CORSRule {
        allowed_origins: vec![origin.to_string()],
        allowed_methods: vec!["PUT".to_string(), "GET".to_string()],
        allowed_headers: vec!["authorization".to_string()],
        expose_headers: vec!["ETag".to_string(), "x-oss-test".to_string()],
        max_age_seconds: Some(100),
    }
}

async fn put_cors(client: &Client, bucket: &str, config: CORSConfiguration) {
    let result = client
        .put_bucket_cors(&PutBucketCorsRequest {
            bucket: Some(bucket.to_string()),
            cors_configuration: Some(config),
            ..Default::default()
        })
        .await
        .expect("put_bucket_cors failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

/// Reads the CORS configuration of `bucket`, mapping the service's "no
/// configuration" answer to `None`. A bucket that never had rules, and one whose
/// rules were just written or deleted, both answer that way until the change
/// reaches the reader.
async fn try_get_cors(client: &Client, bucket: &str) -> Option<CORSConfiguration> {
    match client
        .get_bucket_cors(&GetBucketCorsRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            assert!(result.headers().get("x-oss-request-id").is_some());
            Some(result.cors_configuration.expect("a configuration body"))
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 404);
            assert_eq!(e.error_code(), "NoSuchCORSConfiguration");
            None
        }
    }
}

/// Waits until the bucket serves `count` rules, so a test never reads a
/// configuration the previous PUT has not published yet.
async fn wait_cors(client: &Client, bucket: &str, count: usize) -> CORSConfiguration {
    for _ in 0..20 {
        if let Some(configuration) = try_get_cors(client, bucket).await {
            if configuration.cors_rules.len() == count {
                return configuration;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the CORS configuration of {bucket} never showed {count} rules");
}

/// Waits until the bucket stops serving any configuration, which is what a
/// successful DELETE leaves behind.
async fn wait_cors_gone(client: &Client, bucket: &str) {
    for _ in 0..20 {
        if try_get_cors(client, bucket).await.is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the CORS configuration of {bucket} was never removed");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_bucket_cors() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_cors(
        &client,
        &bucket,
        CORSConfiguration {
            cors_rules: vec![
                full_rule("http://www.aliyun.com"),
                CORSRule {
                    allowed_origins: vec!["*".to_string()],
                    allowed_methods: vec!["GET".to_string()],
                    ..Default::default()
                },
            ],
            response_vary: Some(true),
        },
    )
    .await;

    let configuration = wait_cors(&client, &bucket, 2).await;
    assert_eq!(configuration.response_vary, Some(true));
    let rules = &configuration.cors_rules;
    assert_eq!(
        rules[0].allowed_origins,
        vec!["http://www.aliyun.com".to_string()]
    );
    assert_eq!(
        rules[0].allowed_methods,
        vec!["PUT".to_string(), "GET".to_string()]
    );
    assert_eq!(rules[0].allowed_headers, vec!["authorization".to_string()]);
    assert_eq!(
        rules[0].expose_headers,
        vec!["ETag".to_string(), "x-oss-test".to_string()]
    );
    assert_eq!(rules[0].max_age_seconds, Some(100));
    assert_eq!(rules[1].allowed_origins, vec!["*".to_string()]);
    assert!(rules[1].allowed_headers.is_empty());
    assert!(rules[1].expose_headers.is_empty());
    assert_eq!(rules[1].max_age_seconds, None);

    let result = client
        .delete_bucket_cors(&DeleteBucketCorsRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_cors failed");
    // The service answers a successful DELETE with an empty 204.
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
    wait_cors_gone(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A second PUT replaces the whole rule set, including the elements the new body
/// leaves out.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_cors_overwrites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_cors(
        &client,
        &bucket,
        CORSConfiguration {
            cors_rules: vec![
                full_rule("http://www.aliyun.com"),
                full_rule("https://www.aliyun.com"),
            ],
            response_vary: Some(true),
        },
    )
    .await;
    wait_cors(&client, &bucket, 2).await;

    // The whole configuration is replaced, not merged into the previous one.
    put_cors(
        &client,
        &bucket,
        CORSConfiguration {
            cors_rules: vec![CORSRule {
                allowed_origins: vec!["*".to_string()],
                allowed_methods: vec!["GET".to_string()],
                ..Default::default()
            }],
            ..Default::default()
        },
    )
    .await;

    let configuration = wait_cors(&client, &bucket, 1).await;
    let rules = &configuration.cors_rules;
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].allowed_origins, vec!["*".to_string()]);
    assert_eq!(rules[0].allowed_methods, vec!["GET".to_string()]);
    assert!(rules[0].expose_headers.is_empty());
    assert!(!configuration.response_vary.unwrap_or(false));

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `cors` subresource, which only lands in the
/// canonicalized resource when the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_cors_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_cors(
        &client,
        &bucket,
        CORSConfiguration {
            cors_rules: vec![full_rule("http://www.aliyun.com")],
            ..Default::default()
        },
    )
    .await;

    let configuration = wait_cors(&client, &bucket, 1).await;
    assert_eq!(
        configuration.cors_rules[0].allowed_origins,
        vec!["http://www.aliyun.com".to_string()]
    );

    let result = client
        .delete_bucket_cors(&DeleteBucketCorsRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_cors failed with a V1 signature");
    assert_eq!(result.status(), 204);

    delete_bucket(&client, &bucket).await;
}

/// A preflight is answered from the CORS rules of the bucket, and the answer is the response header
/// set rather than a body. Go's integration case asserts that an origin and a method one of the
/// rules allows is answered `200`, which is what this covers; what the service writes into the
/// `Access-Control-Allow-*` headers, and how a preflight the rules deny is answered, are left to a
/// real-machine run.
#[tokio::test]
#[serial_test::serial]
async fn test_option_object_preflight() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("cors-preflight");

    create_bucket(&client, &bucket).await;
    put_text(&client, &bucket, &key, "hi oss").await;

    put_cors(
        &client,
        &bucket,
        CORSConfiguration {
            cors_rules: vec![CORSRule {
                allowed_origins: vec!["*".to_string()],
                allowed_methods: vec!["PUT".to_string(), "GET".to_string()],
                allowed_headers: vec!["*".to_string()],
                expose_headers: vec!["ETag".to_string()],
                max_age_seconds: Some(100),
            }],
            ..Default::default()
        },
    )
    .await;
    wait_cors(&client, &bucket, 1).await;

    let result = client
        .option_object(&OptionObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            origin: Some("http://www.aliyun.com".to_string()),
            access_control_request_method: Some("PUT".to_string()),
            access_control_request_headers: Some("x-oss-test1,x-oss-test2".to_string()),
            ..Default::default()
        })
        .await
        .expect("option_object failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());

    // The typed getters read the response headers, so the two views of the answer can never
    // disagree about which headers the preflight carried.
    assert_eq!(
        result.access_control_allow_origin(),
        result.headers().get("access-control-allow-origin")
    );
    assert_eq!(
        result.access_control_allow_methods(),
        result.headers().get("access-control-allow-methods")
    );
    assert_eq!(
        result.access_control_allow_headers(),
        result.headers().get("access-control-allow-headers")
    );
    assert_eq!(
        result.access_control_expose_headers(),
        result.headers().get("access-control-expose-headers")
    );
    assert_eq!(
        result.access_control_max_age(),
        result
            .headers()
            .get("access-control-max-age")
            .and_then(|value| value.parse::<i64>().ok())
    );

    delete_bucket(&client, &bucket).await;
}

/// A preflight names an object, so it fails the way the other CORS operations do when the bucket is
/// missing: Go asserts `404 NoSuchBucket` with EC `0015-00000101`.
#[tokio::test]
#[serial_test::serial]
async fn test_option_object_bucket_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .option_object(&OptionObjectRequest {
            bucket: Some(bucket),
            key: Some(unique_key("cors-preflight")),
            origin: Some("http://www.aliyun.com".to_string()),
            access_control_request_method: Some("PUT".to_string()),
            ..Default::default()
        })
        .await
        .expect_err("a preflight of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
    assert_eq!(e.ec(), "0015-00000101");
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_cors_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_cors(&PutBucketCorsRequest {
            bucket: Some(bucket.clone()),
            cors_configuration: Some(CORSConfiguration {
                cors_rules: vec![full_rule("http://www.aliyun.com")],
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
        .get_bucket_cors(&GetBucketCorsRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_bucket_cors(&DeleteBucketCorsRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be deletable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
