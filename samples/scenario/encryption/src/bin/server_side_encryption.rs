//! Demonstrates an object-level SSE-OSS (AES256) round trip in a versioned test bucket.
//!
//! Run: cargo run --bin server_side_encryption -- --region <region> --bucket <bucket> [--endpoint <endpoint>]
//!
//! Unlike the C++ CustomMasterCipher example, this Rust SDK has no client-side
//! encryption client. OSS manages the encryption keys; only the object key is generated locally.

use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{
    DeleteObjectRequest, GetBucketVersioningRequest, GetObjectRequest, PutObjectRequest,
};
use futures_util::TryStreamExt;
use rand::{TryRngCore, rngs::OsRng};

const SSE: &str = "AES256";
const PAYLOAD: &str = "A Rust OSS SDK server-side encryption round trip.\n";

async fn verify(
    client: &Client,
    bucket: &str,
    key: &str,
    version: &str,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut object = client
        .get_object(
            &GetObjectRequest::default()
                .with_bucket(bucket)
                .with_key(key)
                .with_version_id(version),
        )
        .await?;
    if object.status() != 200 || object.server_side_encryption() != SSE {
        return Err(format!(
            "expected HTTP 200 and {SSE} for {key}, got HTTP {} and encryption {:?}",
            object.status(),
            object.server_side_encryption(),
        )
        .into());
    }

    // Check the returned plaintext byte for byte, not just the encryption header.
    let mut remaining = PAYLOAD.as_bytes();
    while let Some(chunk) = object.body_mut().try_next().await? {
        remaining = remaining
            .strip_prefix(chunk.as_ref())
            .ok_or("downloaded bytes differ from the uploaded payload")?;
    }
    if !remaining.is_empty() {
        return Err("downloaded payload is incomplete".into());
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut region = String::new();
    let mut bucket = String::new();
    let mut key = String::new();
    let mut endpoint = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--region" => region = args.next().unwrap_or_default(),
            "--bucket" => bucket = args.next().unwrap_or_default(),
            "--key" => key = args.next().unwrap_or_default(),
            "--endpoint" => endpoint = args.next().unwrap_or_default(),
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() || !key.is_empty() {
        eprintln!(
            "Usage: <sample> --region <region> --bucket <versioned-test-bucket> [--endpoint <endpoint>]"
        );
        std::process::exit(1);
    }
    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let bucket = bucket.as_str();
    let versioning = client
        .get_bucket_versioning(&GetBucketVersioningRequest::default().with_bucket(bucket))
        .await?;
    if versioning.versioning_status() != "Enabled" {
        return Err(
            "use a test bucket with versioning already enabled for exact-version cleanup".into(),
        );
    }

    let mut nonce = [0u8; 16];
    OsRng.try_fill_bytes(&mut nonce)?;
    let key = format!(
        "samples/encryption/sse-{:032x}.txt",
        u128::from_be_bytes(nonce)
    );
    let put = PutObjectRequest::default()
        .with_bucket(bucket)
        .with_key(&key)
        .with_server_side_encryption(SSE)
        .with_body(RequestBody::from_string(PAYLOAD));
    let uploaded = client
        .put_object(&put)
        .await
        .map_err(|err| format!("PUT not confirmed for {key}; no cleanup attempted: {err}"))?;
    let version = uploaded.version_id();
    if version.is_empty() || version == "null" {
        return Err(
            format!("PUT for {key} returned no unique version; no cleanup attempted").into(),
        );
    }
    println!("Uploaded {key}, version {version}");

    let checked = verify(&client, bucket, &key, version).await;
    // Attempt cleanup even when GET or verification failed. Never delete by bare key.
    let cleanup = client
        .delete_object(
            &DeleteObjectRequest::default()
                .with_bucket(bucket)
                .with_key(&key)
                .with_version_id(version),
        )
        .await
        .map_err(|err| format!("failed to delete {key}, version {version}: {err}"));
    match cleanup {
        Ok(_) => println!("Deleted {key}, version {version}"),
        Err(err) if checked.is_ok() => return Err(err.into()),
        Err(err) => eprintln!("{err}"),
    }
    checked?;
    println!("Verified {SSE} and all {} plaintext bytes", PAYLOAD.len());
    Ok(())
}
