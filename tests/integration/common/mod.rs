//! Shared integration-test configuration and helpers.
//!
//! Configuration is read from the `OSS_TEST_*` environment variables set by
//! the test environment script. Tests print a notice and skip when the
//! variables are absent.
#![allow(dead_code)]

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose;

use alibabacloud_oss_sdk_rust_v2::client::Client;
use alibabacloud_oss_sdk_rust_v2::config::Config;
use alibabacloud_oss_sdk_rust_v2::credential::StaticCredentialsProvider;
use alibabacloud_oss_sdk_rust_v2::models::{
    CreateBucketConfiguration, DeleteBucketRequest, PutBucketRequest,
};
use alibabacloud_oss_sdk_rust_v2::models::{GetObjectRequest, PutObjectRequest, PutObjectResult};
use alibabacloud_oss_sdk_rust_v2::{BodyDataReader, RequestBody, ServiceError, SignatureVersion};

pub type TestError = Box<dyn std::error::Error + Send + Sync>;

pub struct EnvConfig {
    pub endpoint: String,
    pub region: String,
    pub access_key_id: String,
    pub access_key_secret: String,
    pub bucket_prefix: String,
}

pub fn load_env_config() -> Option<EnvConfig> {
    let endpoint = std::env::var("OSS_TEST_ENDPOINT").ok()?;
    let region = std::env::var("OSS_TEST_REGION").ok()?;
    let access_key_id = std::env::var("OSS_TEST_ACCESS_KEY_ID").ok()?;
    let access_key_secret = std::env::var("OSS_TEST_ACCESS_KEY_SECRET").ok()?;
    let bucket_prefix = std::env::var("OSS_TEST_BUCKET_PREFIX").ok()?;
    if endpoint.is_empty()
        || region.is_empty()
        || access_key_id.is_empty()
        || access_key_secret.is_empty()
        || bucket_prefix.is_empty()
    {
        return None;
    }
    Some(EnvConfig {
        endpoint,
        region,
        access_key_id,
        access_key_secret,
        bucket_prefix,
    })
}

#[macro_export]
macro_rules! env_config_or_skip {
    () => {
        match $crate::common::load_env_config() {
            Some(cfg) => cfg,
            None => {
                eprintln!("OSS_TEST_* environment variables not set. Skipping test.");
                return;
            }
        }
    };
}

fn client_with(cfg: &EnvConfig, ak: &str, sk: &str, version: Option<SignatureVersion>) -> Client {
    let mut config = Config::default()
        .with_endpoint(&cfg.endpoint)
        .with_region(&cfg.region)
        .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(ak, sk, &[])));
    if let Some(version) = version {
        config = config.with_signature_version(version);
    }
    Client::new(&config).unwrap()
}

/// Builds a client that keeps the signature version the SDK falls back to.
pub fn make_client(cfg: &EnvConfig, ak: &str, sk: &str) -> Client {
    client_with(cfg, ak, sk, None)
}

/// Builds a client that signs its requests with `version`.
pub fn make_client_with_version(
    cfg: &EnvConfig,
    ak: &str,
    sk: &str,
    version: SignatureVersion,
) -> Client {
    client_with(cfg, ak, sk, Some(version))
}

pub fn default_client(cfg: &EnvConfig) -> Client {
    make_client(cfg, &cfg.access_key_id, &cfg.access_key_secret)
}

/// Builds a globally unique, valid bucket name from the configured prefix.
pub fn unique_bucket_name(prefix: &str) -> String {
    let sanitized: String = prefix
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_lowercase() || c.is_ascii_digit() {
                c
            } else {
                '-'
            }
        })
        .collect();
    let sanitized = sanitized.trim_matches('-');
    let keep = sanitized.len().min(40);
    format!("{}-rust-{}", &sanitized[..keep], millis())
}

pub fn unique_key(base: &str) -> String {
    format!("test-oss-object/{}_{}.txt", base, millis())
}

fn millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis()
}

pub async fn create_bucket(client: &Client, bucket: &str) {
    let result = client
        .put_bucket(&PutBucketRequest {
            bucket: Some(bucket.to_string()),
            create_bucket_configuration: Some(CreateBucketConfiguration {
                storage_class: Some("Standard".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
        .expect("put_bucket failed");
    assert_eq!(result.status(), 200);
}

pub async fn delete_bucket(client: &Client, bucket: &str) {
    let result = client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket failed");
    assert_eq!(result.status(), 204);
}

pub fn service_error<'a>(err: &'a (dyn std::error::Error + 'static)) -> &'a ServiceError {
    err.downcast_ref::<ServiceError>()
        .expect("expected a ServiceError")
}

/// Uploads a text object and asserts a 200 response with an ETag.
pub async fn put_text(client: &Client, bucket: &str, key: &str, content: &str) -> PutObjectResult {
    let result = client
        .put_object(&PutObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            body: Some(RequestBody::from_string(content.to_string())),
            ..Default::default()
        })
        .await
        .expect("put_object failed");
    assert_eq!(result.status(), 200);
    assert!(!result.etag().is_empty());
    result
}

/// Downloads an object and returns its bytes.
pub async fn get_data(client: &Client, bucket: &str, key: &str) -> Vec<u8> {
    let mut result = client
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            ..Default::default()
        })
        .await
        .expect("get_object failed");
    result.get_all_data().await.expect("read body failed")
}

/// An address that never answers an HTTP request, so a callback to it fails.
pub const UNREACHABLE_CALLBACK_URL: &str = "http://223.5.5.5";

/// Base64s a callback parameter that posts `callback_body` to `callback_url`.
pub fn callback_param(callback_url: &str, callback_body: &str) -> String {
    general_purpose::STANDARD.encode(format!(
        "{{\"callbackUrl\":\"{callback_url}\",\"callbackBody\":\"{callback_body}\",\"callbackBodyType\":\"application/x-www-form-urlencoded\"}}"
    ))
}

/// Base64s a callback variable parameter carrying the `x:name` variable.
pub fn callback_var_param(name: &str, value: &str) -> String {
    general_purpose::STANDARD.encode(format!("{{\"x:{name}\":\"{value}\"}}"))
}
