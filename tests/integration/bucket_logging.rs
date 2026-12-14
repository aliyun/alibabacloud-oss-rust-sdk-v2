// Integration tests for bucket logging operations: PutBucketLogging,
// GetBucketLogging, DeleteBucketLogging, and the custom real-time log fields:
// PutUserDefinedLogFieldsConfig, GetUserDefinedLogFieldsConfig,
// DeleteUserDefinedLogFieldsConfig.

use std::time::Duration;

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::models::{
    BucketLoggingStatus, DeleteBucketLoggingRequest, DeleteUserDefinedLogFieldsConfigRequest,
    GetBucketLoggingRequest, GetUserDefinedLogFieldsConfigRequest, LoggingEnabled,
    LoggingHeaderSet, LoggingParamSet, PutBucketLoggingRequest,
    PutUserDefinedLogFieldsConfigRequest, UserDefinedLogFieldsConfiguration,
};

async fn put_logging(client: &Client, bucket: &str, status: BucketLoggingStatus) {
    let result = client
        .put_bucket_logging(&PutBucketLoggingRequest {
            bucket: Some(bucket.to_string()),
            bucket_logging_status: Some(status),
            ..Default::default()
        })
        .await
        .expect("put_bucket_logging failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

fn logging_on(target_bucket: &str, target_prefix: &str) -> BucketLoggingStatus {
    BucketLoggingStatus {
        logging_enabled: Some(LoggingEnabled {
            target_bucket: Some(target_bucket.to_string()),
            target_prefix: Some(target_prefix.to_string()),
            ..Default::default()
        }),
    }
}

/// Reads the logging state of `bucket`. A bucket whose logging was just written,
/// or just switched off, still answers with the previous state until the change
/// reaches the reader.
async fn try_get_logging(client: &Client, bucket: &str) -> BucketLoggingStatus {
    let result = client
        .get_bucket_logging(&GetBucketLoggingRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_bucket_logging failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
    result
        .bucket_logging_status
        .expect("a BucketLoggingStatus body")
}

/// The bucket answers with an empty `LoggingEnabled` container while logging is
/// off, so the target is what tells the two states apart.
fn is_disabled(enabled: Option<&LoggingEnabled>) -> bool {
    enabled.is_none_or(|enabled| enabled.target_bucket.is_none())
}

/// Waits until the bucket reports logging for a target that satisfies `ready`, so
/// a test never reads a configuration the previous PUT has not published yet.
async fn wait_logging<F>(client: &Client, bucket: &str, ready: F) -> LoggingEnabled
where
    F: Fn(&LoggingEnabled) -> bool,
{
    for _ in 0..20 {
        if let Some(enabled) = try_get_logging(client, bucket).await.logging_enabled {
            if ready(&enabled) {
                return enabled;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the logging configuration of {bucket} never settled");
}

/// Waits until the bucket stops reporting a target, which is what a successful
/// DELETE leaves behind.
async fn wait_logging_disabled(client: &Client, bucket: &str) {
    for _ in 0..20 {
        if is_disabled(
            try_get_logging(client, bucket)
                .await
                .logging_enabled
                .as_ref(),
        ) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the logging configuration of {bucket} was never removed");
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_bucket_logging() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let status = try_get_logging(&client, &bucket).await;
    assert!(is_disabled(status.logging_enabled.as_ref()));

    put_logging(&client, &bucket, logging_on(&bucket, "log-")).await;
    let enabled = wait_logging(&client, &bucket, |state| {
        state.target_bucket.as_deref() == Some(bucket.as_str())
    })
    .await;
    assert_eq!(enabled.target_prefix.as_deref(), Some("log-"));

    // The role is an ordinary element of the same container, so a second PUT adds it.
    put_logging(
        &client,
        &bucket,
        BucketLoggingStatus {
            logging_enabled: Some(LoggingEnabled {
                target_bucket: Some(bucket.clone()),
                target_prefix: Some("log-".to_string()),
                logging_role: Some("AliyunOSSLoggingDefaultRole".to_string()),
            }),
        },
    )
    .await;
    let enabled = wait_logging(&client, &bucket, |state| {
        state.logging_role.as_deref() == Some("AliyunOSSLoggingDefaultRole")
    })
    .await;
    assert_eq!(enabled.target_prefix.as_deref(), Some("log-"));

    let result = client
        .delete_bucket_logging(&DeleteBucketLoggingRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_logging failed");
    // The service answers a successful DELETE with an empty 204.
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
    assert!(result.headers().get("date").is_some());
    wait_logging_disabled(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A second PUT replaces the whole container, including the elements the new body
/// leaves out.
#[tokio::test]
#[serial_test::serial]
async fn test_put_bucket_logging_overwrites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_logging(&client, &bucket, logging_on(&bucket, "log-a-")).await;
    wait_logging(&client, &bucket, |state| {
        state.target_prefix.as_deref() == Some("log-a-")
    })
    .await;

    // The prefix is replaced, not kept alongside the previous one, and an empty
    // prefix round-trips as an empty value.
    put_logging(&client, &bucket, logging_on(&bucket, "")).await;
    let enabled = wait_logging(&client, &bucket, |state| {
        state.target_bucket.as_deref() == Some(bucket.as_str())
            && state.target_prefix.as_deref() == Some("")
    })
    .await;
    assert_eq!(enabled.target_prefix.as_deref(), Some(""));

    let result = client
        .delete_bucket_logging(&DeleteBucketLoggingRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_logging failed");
    assert_eq!(result.status(), 204);
    wait_logging_disabled(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A V1 signature covers the `logging` subresource, which only lands in the
/// canonicalized resource when the signer whitelists it.
#[tokio::test]
#[serial_test::serial]
async fn test_bucket_logging_with_the_v1_signature() {
    let cfg = env_config_or_skip!();
    let client = make_client_with_version(
        &cfg,
        &cfg.access_key_id,
        &cfg.access_key_secret,
        SignatureVersion::V1,
    );
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_logging(&client, &bucket, logging_on(&bucket, "log-")).await;
    let enabled = wait_logging(&client, &bucket, |state| {
        state.target_bucket.as_deref() == Some(bucket.as_str())
    })
    .await;
    assert_eq!(enabled.target_prefix.as_deref(), Some("log-"));

    let result = client
        .delete_bucket_logging(&DeleteBucketLoggingRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket_logging failed with a V1 signature");
    assert_eq!(result.status(), 204);
    wait_logging_disabled(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_bucket_logging_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_bucket_logging(&PutBucketLoggingRequest {
            bucket: Some(bucket.clone()),
            bucket_logging_status: Some(logging_on("target-bucket", "log-")),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_bucket_logging(&GetBucketLoggingRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_bucket_logging(&DeleteBucketLoggingRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be deletable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}

fn log_fields(headers: Vec<String>, parameters: Vec<String>) -> UserDefinedLogFieldsConfiguration {
    UserDefinedLogFieldsConfiguration {
        header_set: Some(LoggingHeaderSet { headers }),
        param_set: Some(LoggingParamSet { parameters }),
    }
}

/// Reads the custom log fields of `bucket`. The subresource answers 404 while no
/// configuration is published, which is also the state a DELETE leaves behind.
async fn try_get_log_fields(
    client: &Client,
    bucket: &str,
) -> Option<UserDefinedLogFieldsConfiguration> {
    match client
        .get_user_defined_log_fields_config(&GetUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            assert_eq!(result.status(), 200);
            assert!(result.headers().get("x-oss-request-id").is_some());
            Some(
                result
                    .user_defined_log_fields_configuration
                    .expect("a UserDefinedLogFieldsConfiguration body"),
            )
        }
        Err(err) => {
            let e = service_error(err.as_ref());
            assert_eq!(e.status_code(), 404);
            assert_eq!(e.error_code(), "NoSuchUserDefinedLogFieldsConfig");
            None
        }
    }
}

/// Waits until the bucket publishes a configuration that satisfies `ready`: a
/// just-written set is not readable the instant the PUT returns.
async fn wait_log_fields<F>(
    client: &Client,
    bucket: &str,
    ready: F,
) -> UserDefinedLogFieldsConfiguration
where
    F: Fn(&UserDefinedLogFieldsConfiguration) -> bool,
{
    for _ in 0..20 {
        if let Some(configuration) = try_get_log_fields(client, bucket).await {
            if ready(&configuration) {
                return configuration;
            }
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the log fields configuration of {bucket} never settled");
}

/// Waits until the bucket stops answering with a configuration again.
async fn wait_log_fields_absent(client: &Client, bucket: &str) {
    for _ in 0..20 {
        if try_get_log_fields(client, bucket).await.is_none() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    panic!("the log fields configuration of {bucket} was never removed");
}

async fn put_log_fields(
    client: &Client,
    bucket: &str,
    configuration: UserDefinedLogFieldsConfiguration,
) {
    let result = client
        .put_user_defined_log_fields_config(&PutUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket.to_string()),
            user_defined_log_fields_configuration: Some(configuration),
            ..Default::default()
        })
        .await
        .expect("put_user_defined_log_fields_config failed");
    assert_eq!(result.status(), 200);
    assert!(result.headers().get("x-oss-request-id").is_some());
}

#[tokio::test]
#[serial_test::serial]
async fn test_put_get_delete_user_defined_log_fields_config() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    // A bucket that never configured the fields refuses the read.
    assert!(try_get_log_fields(&client, &bucket).await.is_none());

    put_log_fields(
        &client,
        &bucket,
        log_fields(
            vec!["header1".to_string(), "header2".to_string()],
            vec!["param1".to_string(), "param2".to_string()],
        ),
    )
    .await;
    let configuration = wait_log_fields(&client, &bucket, |state| {
        state.header_set.is_some() && state.param_set.is_some()
    })
    .await;
    assert_eq!(
        configuration
            .header_set
            .as_ref()
            .expect("the header set")
            .headers,
        vec!["header1".to_string(), "header2".to_string()]
    );
    assert_eq!(
        configuration
            .param_set
            .as_ref()
            .expect("the parameter set")
            .parameters,
        vec!["param1".to_string(), "param2".to_string()]
    );

    let result = client
        .delete_user_defined_log_fields_config(&DeleteUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_user_defined_log_fields_config failed");
    // The service answers a successful DELETE with an empty 204.
    assert_eq!(result.status(), 204);
    assert!(result.headers().get("x-oss-request-id").is_some());
    assert!(result.headers().get("date").is_some());
    wait_log_fields_absent(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

/// A second PUT replaces both sets, so a set the new body leaves out is gone.
#[tokio::test]
#[serial_test::serial]
async fn test_put_user_defined_log_fields_config_overwrites() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    put_log_fields(
        &client,
        &bucket,
        log_fields(vec!["header1".to_string()], vec!["param1".to_string()]),
    )
    .await;
    wait_log_fields(&client, &bucket, |state| state.param_set.is_some()).await;

    // Only the headers are written this time, and the list is replaced rather
    // than extended.
    put_log_fields(
        &client,
        &bucket,
        UserDefinedLogFieldsConfiguration {
            header_set: Some(LoggingHeaderSet {
                headers: vec!["header2".to_string(), "header3".to_string()],
            }),
            ..Default::default()
        },
    )
    .await;
    let configuration = wait_log_fields(&client, &bucket, |state| {
        state
            .header_set
            .as_ref()
            .is_some_and(|set| set.headers.len() == 2)
    })
    .await;
    assert_eq!(
        configuration
            .header_set
            .as_ref()
            .expect("the header set")
            .headers,
        vec!["header2".to_string(), "header3".to_string()]
    );
    assert!(configuration.param_set.is_none());

    let result = client
        .delete_user_defined_log_fields_config(&DeleteUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("delete_user_defined_log_fields_config failed");
    assert_eq!(result.status(), 204);
    wait_log_fields_absent(&client, &bucket).await;

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_user_defined_log_fields_config_not_exist() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    let err = client
        .put_user_defined_log_fields_config(&PutUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket.clone()),
            user_defined_log_fields_configuration: Some(log_fields(
                vec!["header1".to_string()],
                vec!["param1".to_string()],
            )),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .get_user_defined_log_fields_config(&GetUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be readable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");

    let err = client
        .delete_user_defined_log_fields_config(&DeleteUserDefinedLogFieldsConfigRequest {
            bucket: Some(bucket),
            ..Default::default()
        })
        .await
        .expect_err("the configuration of a missing bucket should not be deletable");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchBucket");
}
