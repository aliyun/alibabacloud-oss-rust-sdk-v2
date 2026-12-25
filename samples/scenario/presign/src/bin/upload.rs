//! Demonstrates: an app server signs a PUT URL, and a client without credentials uploads through it.
//!
//! Run: cargo run --bin upload -- --region <region> --bucket <bucket>

use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::Headers;
use alibabacloud_oss_v2::client::{Client, PresignOptions};
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{HeadObjectRequest, PutObjectRequest};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

const KEY: &str = "samples/presign/upload.txt";
const CONTENT_TYPE: &str = "text/plain; charset=utf-8";
const BODY: &[u8] = b"Written by a client that holds no OSS credentials.\n";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut region = String::new();
    let mut bucket = String::new();
    let mut endpoint = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--region" => region = args.next().unwrap_or_default(),
            "--bucket" => bucket = args.next().unwrap_or_default(),
            "--endpoint" => endpoint = args.next().unwrap_or_default(),
            "--key" => {
                // This example uses a fixed key; consume the legacy option's value.
                args.next();
            }
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() {
        eprintln!("Usage: <sample> --region <region> --bucket <bucket> [--endpoint <endpoint>]");
        std::process::exit(1);
    }

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let server = Client::from_config(&config);
    let http = reqwest::Client::new();

    // Only the server side reads credentials, and signing sends no request.
    let signed = server
        .presign(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_content_type(CONTENT_TYPE),
            PresignOptions::default().with_expires_in(Duration::from_secs(3600)),
        )
        .await?;
    println!("server signed an upload for {}", KEY);
    println!("  method:  {}", signed.method);
    println!("  url:     {}", signed.url);
    println!(
        "  expires: {}",
        signed
            .expiration
            .map(|moment| moment.to_rfc3339())
            .unwrap_or_default()
    );
    for (name, value) in signed.signed_headers.iter() {
        println!("  signed header: {} = {}", name, value);
    }

    // The client side needs the URL, its method and the signed headers, nothing else.
    let response = http
        .put(&signed.url)
        .headers(http_headers(&signed.signed_headers))
        .body(BODY.to_vec())
        .send()
        .await?;
    let status = response.status();
    let etag = response
        .headers()
        .get("etag")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    if !status.is_success() || etag.is_empty() {
        return Err(format!("client upload through the url: {status}, etag {etag:?}").into());
    }
    println!(
        "client uploaded {} bytes through the url: {}, etag {}",
        BODY.len(),
        status,
        etag
    );

    let head = server
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await?;
    if head.content_length() != BODY.len() as i64 || head.content_type() != CONTENT_TYPE {
        return Err(format!(
            "the object is {} bytes of type {:?}, expected {} of {}",
            head.content_length(),
            head.content_type(),
            BODY.len(),
            CONTENT_TYPE
        )
        .into());
    }
    println!(
        "server reads back {} bytes of type {}, crc64 {}",
        head.content_length(),
        head.content_type(),
        head.hash_crc64()
    );

    // Reuse the same URL so only the signed header changes.
    let mut headers = http_headers(&signed.signed_headers);
    headers.remove(reqwest::header::CONTENT_TYPE);
    let status = http
        .put(&signed.url)
        .headers(headers)
        .body(BODY.to_vec())
        .send()
        .await?
        .status();
    if status.is_success() {
        return Err(format!("a put without the signed header was accepted: {status}").into());
    }
    println!("client that dropped the signed header: {status}, refused");

    Ok(())
}

fn http_headers(headers: &Headers) -> HeaderMap {
    headers
        .iter()
        .filter_map(|(name, value)| {
            Some((
                HeaderName::from_bytes(name.as_bytes()).ok()?,
                HeaderValue::from_str(value).ok()?,
            ))
        })
        .collect()
}
