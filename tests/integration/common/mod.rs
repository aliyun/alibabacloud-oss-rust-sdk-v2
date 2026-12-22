//! Shared integration-test configuration and helpers.
//!
//! Configuration is read from the `OSS_TEST_*` environment variables set by
//! the test environment script. Tests print a notice and skip when the
//! variables are absent.
#![allow(dead_code)]

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose;

use alibabacloud_oss_v2::client::{Client, PresignResult};
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::{CredentialsProvider, StaticCredentialsProvider};
use alibabacloud_oss_v2::models::{
    AbortMultipartUploadRequest, CreateBucketConfiguration, Delete, DeleteBucketRequest,
    DeleteMultipleObjectsRequest, DeleteObjectRequest, ListBucketsRequest,
    ListMultipartUploadsRequest, ListObjectVersionsRequest, ObjectIdentifier, PutBucketRequest,
};
use alibabacloud_oss_v2::models::{
    GetObjectRequest, GetObjectResult, PutObjectRequest, PutObjectResult,
};
use alibabacloud_oss_v2::{RequestBody, ServiceError, SignatureVersion};
use futures_util::TryStreamExt;

pub type TestError = Box<dyn std::error::Error + Send + Sync>;

pub struct EnvConfig {
    pub endpoint: String,
    pub region: String,
    pub access_key_id: String,
    pub access_key_secret: String,
    pub bucket_prefix: String,
    /// The RAM role the tests assume to work with temporary credentials, empty when
    /// `OSS_TEST_RAM_ROLE_ARN` is not set.
    pub ram_role_arn: String,
    /// The account the tests run as, empty when `OSS_TEST_ACCOUNT_ID` is not set. An
    /// agentic bucket name is built from it; the agentic suites read it.
    pub account_id: String,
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
        ram_role_arn: std::env::var("OSS_TEST_RAM_ROLE_ARN").unwrap_or_default(),
        account_id: std::env::var("OSS_TEST_ACCOUNT_ID").unwrap_or_default(),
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

/// Builds a client that signs with `provider` instead of with the keys of the configuration.
pub fn make_client_with_provider(
    cfg: &EnvConfig,
    provider: Arc<dyn CredentialsProvider>,
    version: SignatureVersion,
) -> Client {
    Client::new(
        &Config::default()
            .with_endpoint(&cfg.endpoint)
            .with_region(&cfg.region)
            .with_credentials_provider(provider)
            .with_signature_version(version),
    )
    .expect("client with a credentials provider")
}

/// Returns the DNS-safe bucket name prefix this suite owns.
fn suite_bucket_prefix(prefix: &str) -> String {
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
    format!("{}{}", &sanitized[..keep], SUITE_TAG)
}

/// Builds a globally unique, valid bucket name from the configured prefix.
pub fn unique_bucket_name(prefix: &str) -> String {
    format!("{}{}", suite_bucket_prefix(prefix), millis())
}

/// Recovers the suite prefix from a bucket name, empty when the tag is missing.
fn suite_bucket_prefix_from(bucket: &str) -> String {
    match bucket.split_once(SUITE_TAG) {
        Some((head, _)) => format!("{}{}", head, SUITE_TAG),
        None => String::new(),
    }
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

/// Separates this suite's buckets from other data in the account.
const SUITE_TAG: &str = "-rust-";

/// Guards the one-off sweep for buckets leaked by earlier runs.
static BUCKETS_SWEPT: AtomicBool = AtomicBool::new(false);

/// The largest key count a DeleteMultipleObjects request accepts.
const DELETE_BATCH: usize = 1000;

/// Creates the test bucket, sweeping the buckets leaked by earlier runs first.
pub async fn create_bucket(client: &Client, bucket: &str) {
    let owned_prefix = suite_bucket_prefix_from(bucket);
    assert!(
        owned_prefix.is_empty() || bucket.starts_with(&owned_prefix),
        "{bucket} does not look like a suite bucket"
    );
    if !owned_prefix.is_empty() && !BUCKETS_SWEPT.swap(true, Ordering::AcqRel) {
        clean_buckets_by_prefix(client, &owned_prefix).await;
    }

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

/// Deletes `bucket`, first removing whatever it still holds.
pub async fn delete_bucket(client: &Client, bucket: &str) {
    purge_bucket(client, bucket)
        .await
        .expect("purge_bucket failed");
    let result = client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        })
        .await
        .expect("delete_bucket failed");
    assert_eq!(result.status(), 204);
}

/// Removes everything that keeps a bucket alive.
pub async fn purge_bucket(client: &Client, bucket: &str) -> Result<(), TestError> {
    loop {
        let mut objects = Vec::new();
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
                .await?;
            for version in result.versions() {
                objects.push(ObjectIdentifier {
                    key: version.key.clone().unwrap_or_default(),
                    version_id: version.version_id.clone(),
                });
            }
            for marker in result.delete_markers() {
                objects.push(ObjectIdentifier {
                    key: marker.key.clone().unwrap_or_default(),
                    version_id: marker.version_id.clone(),
                });
            }
            if !result.is_truncated() {
                break;
            }
            key_marker = result.next_key_marker().to_string();
            version_id_marker = result.next_version_id_marker().to_string();
        }

        let mut found = objects.len();
        let mut uploads = 0usize;
        let mut key_marker = String::new();
        let mut upload_id_marker = String::new();
        loop {
            let result = client
                .list_multipart_uploads(&ListMultipartUploadsRequest {
                    bucket: Some(bucket.to_string()),
                    key_marker: (!key_marker.is_empty()).then(|| key_marker.clone()),
                    upload_id_marker: (!upload_id_marker.is_empty())
                        .then(|| upload_id_marker.clone()),
                    ..Default::default()
                })
                .await?;
            for upload in result.uploads() {
                client
                    .abort_multipart_upload(&AbortMultipartUploadRequest {
                        bucket: Some(bucket.to_string()),
                        key: upload.key.clone(),
                        upload_id: upload.upload_id.clone(),
                        ..Default::default()
                    })
                    .await?;
                uploads += 1;
            }
            if !result.is_truncated() {
                break;
            }
            key_marker = result.next_key_marker().to_string();
            upload_id_marker = result.next_upload_id_marker().to_string();
        }

        // A delete that names no version id would only write another marker.
        while !objects.is_empty() {
            let take = objects.len().min(DELETE_BATCH);
            let chunk: Vec<ObjectIdentifier> = objects.drain(..take).collect();
            client
                .delete_multiple_objects(&DeleteMultipleObjectsRequest {
                    bucket: Some(bucket.to_string()),
                    delete: Some(Delete {
                        objects: chunk,
                        quiet: Some(true),
                    }),
                    ..Default::default()
                })
                .await?;
        }

        found += uploads;
        if found == 0 {
            break;
        }
    }

    Ok(())
}

/// Deletes every bucket under `prefix`, logging instead of raising failures.
async fn clean_buckets_by_prefix(client: &Client, prefix: &str) {
    assert!(
        !prefix.is_empty(),
        "an empty bucket prefix is not sweepable"
    );

    // Bounded so a bucket that resists deletion cannot loop forever.
    for _ in 0..3 {
        match buckets_with_prefix(client, prefix).await {
            Ok(names) if names.is_empty() => break,
            Ok(names) => {
                for name in names {
                    if let Err(err) = purge_bucket(client, &name).await {
                        eprintln!("failed to purge the leaked bucket {name}: {err}");
                        continue;
                    }
                    if let Err(err) = client
                        .delete_bucket(&DeleteBucketRequest {
                            bucket: Some(name.clone()),
                            ..Default::default()
                        })
                        .await
                    {
                        eprintln!("failed to delete the leaked bucket {name}: {err}");
                    }
                }
            }
            Err(err) => {
                eprintln!("failed to list the leaked buckets: {err}");
                break;
            }
        }
    }
}

/// Returns the names of the buckets under `prefix`.
async fn buckets_with_prefix(client: &Client, prefix: &str) -> Result<Vec<String>, TestError> {
    let mut names = Vec::new();
    let mut marker = String::new();
    loop {
        let result = client
            .list_buckets(&ListBucketsRequest {
                prefix: Some(prefix.to_string()),
                marker: (!marker.is_empty()).then(|| marker.clone()),
                max_keys: Some(1000),
                ..Default::default()
            })
            .await?;
        names.extend(
            result
                .buckets()
                .iter()
                .filter(|b| b.name.as_deref().is_some_and(|n| n.starts_with(prefix)))
                .map(|b| b.name.clone().unwrap_or_default()),
        );
        if !result.is_truncated() {
            break;
        }
        marker = result.next_marker().to_string();
    }
    Ok(names)
}

pub fn service_error<'a>(err: &'a (dyn std::error::Error + 'static)) -> &'a ServiceError {
    err.downcast_ref::<ServiceError>()
        .expect("expected a ServiceError")
}

/// Reads a file from `tests/data`, which holds what the tests upload.
pub fn data(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{} is not readable: {e}", path.display()))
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
    read_body(&mut result).await
}

/// Polls a future once with a waker that runs nothing. `Pending` reports a future
/// that waits, and dropping it then leaves whatever it was waiting on untouched.
pub fn poll_once<F>(future: &mut F) -> std::task::Poll<F::Output>
where
    F: std::future::Future + Unpin,
{
    let waker = futures_util::task::noop_waker();
    let mut cx = std::task::Context::from_waker(&waker);
    std::pin::Pin::new(future).poll(&mut cx)
}

/// Reads a body chunk by chunk into one buffer.
pub async fn read_body(result: &mut GetObjectResult) -> Vec<u8> {
    let mut data = Vec::new();
    while let Some(body) = result.body_mut() {
        match body.try_next().await.expect("read body failed") {
            Some(chunk) => data.extend_from_slice(&chunk),
            None => break,
        }
    }
    data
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

/// The status and the body text of a raw response.
pub async fn status_and_body(response: reqwest::Response) -> (u16, String) {
    let status = response.status().as_u16();
    (status, response.text().await.unwrap_or_default())
}

/// The value of a response header, empty when the header is absent.
pub fn header_of(response: &reqwest::Response, name: &str) -> String {
    response
        .headers()
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

/// The keys of the query part of a URL.
pub fn query_keys(url: &str) -> Vec<&str> {
    url.split_once('?')
        .map(|(_, query)| {
            query
                .split('&')
                .filter_map(|pair| pair.split('=').next())
                .collect()
        })
        .unwrap_or_default()
}

/// The value of the query parameter `name`, empty when the parameter carries none.
pub fn query_value(url: &str, name: &str) -> String {
    url.split_once('?')
        .map(|(_, query)| {
            query
                .split('&')
                .find(|pair| pair.split('=').next() == Some(name))
                .and_then(|pair| pair.split_once('='))
                .map(|(_, value)| value.to_string())
                .unwrap_or_default()
        })
        .unwrap_or_default()
}

/// The value of the query parameter `name`, percent-decoded.
pub fn decoded_query_value(url: &str, name: &str) -> String {
    percent_encoding::percent_decode_str(&query_value(url, name))
        .decode_utf8_lossy()
        .to_string()
}

/// The URL with the query parameter `name` removed.
pub fn url_without_query(url: &str, name: &str) -> String {
    let Some((before, query)) = url.split_once('?') else {
        return url.to_string();
    };

    let kept: Vec<&str> = query
        .split('&')
        .filter(|pair| pair.split('=').next() != Some(name))
        .collect();

    if kept.is_empty() {
        before.to_string()
    } else {
        format!("{}?{}", before, kept.join("&"))
    }
}

/// Asserts that the URL carries the authentication parameters of `version` in
/// its query, and none of the other version's.
pub fn assert_auth_query(result: &PresignResult, version: SignatureVersion) {
    let keys = query_keys(result.url.as_str());
    let has = |name: &str| keys.contains(&name);
    match version {
        SignatureVersion::V1 => {
            assert!(has("OSSAccessKeyId"), "url: {}", result.url);
            assert!(has("Expires"), "url: {}", result.url);
            assert!(has("Signature"), "url: {}", result.url);
            assert!(!has("x-oss-signature"), "url: {}", result.url);
        }
        SignatureVersion::V4 => {
            assert!(has("x-oss-signature-version"), "url: {}", result.url);
            assert!(has("x-oss-credential"), "url: {}", result.url);
            assert!(has("x-oss-date"), "url: {}", result.url);
            assert!(has("x-oss-expires"), "url: {}", result.url);
            assert!(has("x-oss-signature"), "url: {}", result.url);
            assert!(!has("Signature"), "url: {}", result.url);
        }
    }
}

/// Sends a presigned request with a plain HTTP client, with the body and the
/// signed headers the URL expects.
pub async fn send_presigned(result: &PresignResult, body: Option<&str>) -> reqwest::Response {
    let method =
        reqwest::Method::from_bytes(result.method.as_str().as_bytes()).expect("presigned method");
    let mut request = reqwest::Client::new().request(method, result.url.as_str());
    if let Some(body) = body {
        request = request.body(body.to_string());
    }
    for (name, value) in result.signed_headers.iter() {
        request = request.header(name, value);
    }
    request.send().await.expect("presigned request failed")
}

/// Sends a presigned request with one of its signed headers left out.
pub async fn send_presigned_without(result: &PresignResult, name: &str) -> reqwest::Response {
    let method =
        reqwest::Method::from_bytes(result.method.as_str().as_bytes()).expect("presigned method");
    let mut request = reqwest::Client::new().request(method, result.url.as_str());
    for (header, value) in result.signed_headers.iter() {
        if header != name {
            request = request.header(header, value);
        }
    }
    request.send().await.expect("presigned request failed")
}

/// Deletes an object on the way out of a test.
pub async fn remove_object(client: &Client, bucket: &str, key: &str) {
    let result = client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            ..Default::default()
        })
        .await
        .expect("delete_object failed");
    assert_eq!(result.status(), 204);
}
