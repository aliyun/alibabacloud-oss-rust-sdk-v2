//! Integration tests that work with the temporary credentials of an assumed RAM role.
//!
//! The credentials come from the STS `AssumeRole` call, signed here by the simplified implementation
//! below with the keys of the configuration. A test skips when `OSS_TEST_RAM_ROLE_ARN` is unset.
//!
//! Two signature paths are covered for both signature versions: the header path, in which the
//! ordinary interfaces carry the token in the `x-oss-security-token` request header, and the query
//! path, in which a presigned URL carries it as a request parameter.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use base64::Engine;
use base64::engine::general_purpose;
use chrono::{DateTime, Utc};
use hmac::{Hmac, KeyInit, Mac};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use sha1::Sha1;

use alibabacloud_oss_sdk_rust_v2::SignatureVersion;
use alibabacloud_oss_sdk_rust_v2::client::{Client, PresignOptions};
use alibabacloud_oss_sdk_rust_v2::credential::{Credentials, StaticCredentialsProvider};
use alibabacloud_oss_sdk_rust_v2::models::{
    GetObjectRequest, HeadObjectRequest, ListObjectsV2Request, PutObjectRequest,
};

use crate::common::*;
use crate::env_config_or_skip;

/// The address the STS RPC API is called at.
const STS_ENDPOINT: &str = "https://sts.aliyuncs.com/";

/// The bytes the STS RPC signature leaves literal: letters, digits and `-._~`.
const UNRESERVED: &AsciiSet = &NON_ALPHANUMERIC
    .remove(b'-')
    .remove(b'.')
    .remove(b'_')
    .remove(b'~');

/// The query parameter a presigned URL of `version` carries the security token in.
fn token_query_name(version: SignatureVersion) -> &'static str {
    match version {
        SignatureVersion::V1 => "security-token",
        SignatureVersion::V4 => "x-oss-security-token",
    }
}

/// Escapes `input` for the STS RPC signature.
fn rpc_encode(input: &str) -> String {
    utf8_percent_encode(input, UNRESERVED).collect()
}

/// A string field of a JSON object, empty when the field is absent or not a string.
fn json_str(object: &serde_json::Value, name: &str) -> String {
    object
        .get(name)
        .and_then(|value| value.as_str())
        .unwrap_or_default()
        .to_string()
}

/// A value that differs between calls, for the SignatureNonce of an RPC request.
fn nonce() -> String {
    format!(
        "{}-{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos(),
        rand::random::<u32>()
    )
}

/// Assumes the configured role and returns the temporary credentials STS hands out.
///
/// The parameters are ordered by name and escaped into one string, which is signed with HMAC-SHA1
/// keyed by the secret followed by `&`, and the signature rides in the query. A refused call is
/// reported by its status and error code.
async fn assume_role(cfg: &EnvConfig, session: &str) -> Result<Credentials, TestError> {
    let mut params: BTreeMap<&str, String> = BTreeMap::new();
    params.insert("Action", "AssumeRole".to_string());
    params.insert("Version", "2015-04-01".to_string());
    params.insert("Format", "JSON".to_string());
    params.insert("SignatureMethod", "HMAC-SHA1".to_string());
    params.insert("SignatureVersion", "1.0".to_string());
    params.insert("SignatureNonce", nonce());
    params.insert("AccessKeyId", cfg.access_key_id.clone());
    params.insert(
        "Timestamp",
        Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string(),
    );
    params.insert("RoleArn", cfg.ram_role_arn.clone());
    params.insert("RoleSessionName", session.to_string());
    params.insert("DurationSeconds", "3600".to_string());

    let canonical = params
        .iter()
        .map(|(name, value)| format!("{}={}", rpc_encode(name), rpc_encode(value)))
        .collect::<Vec<String>>()
        .join("&");

    let string_to_sign = format!("GET&{}&{}", rpc_encode("/"), rpc_encode(&canonical));
    let mut mac = Hmac::<Sha1>::new_from_slice(format!("{}&", cfg.access_key_secret).as_bytes())
        .expect("HMAC accepts any key length");
    mac.update(string_to_sign.as_bytes());
    let signature = general_purpose::STANDARD.encode(mac.finalize().into_bytes());

    let response = reqwest::Client::new()
        .get(format!(
            "{STS_ENDPOINT}?{canonical}&Signature={}",
            rpc_encode(&signature)
        ))
        .send()
        .await?;
    let status = response.status();
    let body = response.text().await?;

    let parsed: serde_json::Value =
        serde_json::from_str(&body).map_err(|err| format!("sts response is not json: {err}"))?;

    if !status.is_success() {
        return Err(format!(
            "assume role failed with {status}: {}",
            json_str(&parsed, "Code")
        )
        .into());
    }

    let credentials = parsed.get("Credentials").cloned().unwrap_or_default();
    let expiration = json_str(&credentials, "Expiration");

    Ok(Credentials {
        access_key_id: json_str(&credentials, "AccessKeyId"),
        access_key_secret: json_str(&credentials, "AccessKeySecret"),
        security_token: json_str(&credentials, "SecurityToken"),
        expires: DateTime::parse_from_rfc3339(&expiration)
            .ok()
            .map(|time| time.with_timezone(&Utc)),
    })
}

/// A client that signs `version` with the temporary credentials.
fn token_client(cfg: &EnvConfig, token: &Credentials, version: SignatureVersion) -> Client {
    let provider = StaticCredentialsProvider::new(
        &token.access_key_id,
        &token.access_key_secret,
        &[token.security_token.as_str()],
    );

    make_client_with_provider(cfg, Arc::new(provider), version)
}

/// A client that signs with the temporary keys and carries no security token.
fn tokenless_client(cfg: &EnvConfig, token: &Credentials, version: SignatureVersion) -> Client {
    let provider =
        StaticCredentialsProvider::new(&token.access_key_id, &token.access_key_secret, &[]);

    make_client_with_provider(cfg, Arc::new(provider), version)
}

/// The credentials of the assumed role, or `None` after the skip notice when no role is
/// configured.
async fn token_or_skip(cfg: &EnvConfig, session: &str) -> Option<Credentials> {
    if cfg.ram_role_arn.is_empty() {
        eprintln!("OSS_TEST_RAM_ROLE_ARN is not set. Skipping test.");
        return None;
    }

    Some(assume_role(cfg, session).await.expect("assume role failed"))
}

/// The ordinary interfaces sign the security token into the request header, and the temporary keys
/// are refused without it.
async fn check_sts_header_signing(cfg: &EnvConfig, version: SignatureVersion) {
    let Some(token) = token_or_skip(cfg, "rust-sdk-test").await else {
        return;
    };
    assert!(
        !token.security_token.is_empty(),
        "the assumed role hands out a token"
    );
    assert!(
        token.expires.is_some(),
        "the assumed role hands out an expiry time"
    );

    let client = token_client(cfg, &token, version);
    let owner = default_client(cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("sts token object");
    let content = "hello sts token";

    create_bucket(&owner, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    assert_eq!(get_data(&client, &bucket, &key).await, content.as_bytes());

    let head = client
        .head_object(&HeadObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect("head_object failed");
    assert_eq!(head.status(), 200);

    let listed = client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(bucket.clone()),
            ..Default::default()
        })
        .await
        .expect("list_objects_v2 failed");
    assert!(
        listed
            .contents()
            .iter()
            .any(|object| object.key.as_deref() == Some(key.as_str())),
        "the role lists the object it wrote"
    );

    // The same keys with no token to sign with are refused.
    let keyless = tokenless_client(cfg, &token, version);
    let err = keyless
        .get_object(&GetObjectRequest {
            bucket: Some(bucket.clone()),
            key: Some(key.clone()),
            ..Default::default()
        })
        .await
        .expect_err("a request without the token is refused");
    let service = service_error(err.as_ref());
    assert_eq!(
        service.status_code(),
        403,
        "code={}, message={}",
        service.error_code(),
        service.error_message()
    );

    remove_object(&client, &bucket, &key).await;
    delete_bucket(&owner, &bucket).await;
}

/// A presigned URL signed with the temporary credentials carries the security token in its query,
/// and reads or writes for a caller that has no credentials at all.
async fn check_sts_presign(cfg: &EnvConfig, version: SignatureVersion) {
    let Some(token) = token_or_skip(cfg, "rust-sdk-presign").await else {
        return;
    };
    let client = token_client(cfg, &token, version);

    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("presign sts token");
    let content = "hello presigned sts token";
    let token_name = token_query_name(version);

    // The bucket belongs to the configured account; the object is written with the role.
    let owner = default_client(cfg);
    create_bucket(&owner, &bucket).await;
    put_text(&client, &bucket, &key, content).await;

    // GetObject presigns a URL carrying the token and the credentials it was signed with.
    let result = client
        .presign(
            &GetObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign get_object with a security token failed");
    assert_eq!(result.method, http::Method::GET);
    assert_auth_query(&result, version);
    assert_eq!(
        decoded_query_value(result.url.as_str(), token_name),
        token.security_token
    );
    match version {
        SignatureVersion::V1 => {
            assert_eq!(
                decoded_query_value(result.url.as_str(), "OSSAccessKeyId"),
                token.access_key_id
            );
        }
        SignatureVersion::V4 => {
            assert!(
                decoded_query_value(result.url.as_str(), "x-oss-credential")
                    .starts_with(&token.access_key_id),
                "url: {}",
                result.url
            );
        }
    }
    assert!(result.signed_headers.get("x-oss-security-token").is_none());

    let response = send_presigned(&result, None).await;
    let (status, body) = status_and_body(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert_eq!(body, content);

    // The token is a signed parameter: the same URL without it no longer matches.
    let response = reqwest::Client::new()
        .get(url_without_query(result.url.as_str(), token_name))
        .send()
        .await
        .expect("the request without the token failed");
    let (status, body) = status_and_body(response).await;
    assert_eq!(status, 403, "body: {body}");

    // HeadObject presigns a HEAD URL carrying the same token.
    let head = client
        .presign(
            &HeadObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign head_object with a security token failed");
    assert_eq!(head.method, http::Method::HEAD);
    assert_eq!(
        decoded_query_value(head.url.as_str(), token_name),
        token.security_token
    );
    let response = send_presigned(&head, None).await;
    let content_length = header_of(&response, "content-length");
    let (status, body) = status_and_body(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert_eq!(content_length, content.len().to_string());

    // PutObject presigns an upload whose token rides in the URL.
    let put_key = unique_key("presign sts token put");
    let uploaded = "hello presigned sts put";
    let put = client
        .presign(
            &PutObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(put_key.clone()),
                content_type: Some("text/plain".to_string()),
                ..Default::default()
            },
            PresignOptions::default(),
        )
        .await
        .expect("presign put_object with a security token failed");
    assert_eq!(put.method, http::Method::PUT);
    assert_eq!(
        decoded_query_value(put.url.as_str(), token_name),
        token.security_token
    );
    let response = send_presigned(&put, Some(uploaded)).await;
    let (status, body) = status_and_body(response).await;
    assert_eq!(status, 200, "body: {body}");
    assert_eq!(
        get_data(&client, &bucket, &put_key).await,
        uploaded.as_bytes()
    );

    remove_object(&client, &bucket, &key).await;
    remove_object(&client, &bucket, &put_key).await;
    delete_bucket(&owner, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_sts_header_signing_v4() {
    let cfg = env_config_or_skip!();
    check_sts_header_signing(&cfg, SignatureVersion::V4).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_sts_header_signing_v1() {
    let cfg = env_config_or_skip!();
    check_sts_header_signing(&cfg, SignatureVersion::V1).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_sts_presign_v4() {
    let cfg = env_config_or_skip!();
    check_sts_presign(&cfg, SignatureVersion::V4).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_sts_presign_v1() {
    let cfg = env_config_or_skip!();
    check_sts_presign(&cfg, SignatureVersion::V1).await;
}
