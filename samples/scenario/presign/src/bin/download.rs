//! Demonstrates: an app server signs read URLs, and a client without credentials downloads through them.
//!
//! Run: cargo run --bin download -- --region <region> --bucket <bucket>

use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::client::{Client, PresignOptions};
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{GetObjectRequest, HeadObjectRequest, PutObjectRequest};
use alibabacloud_oss_v2::{Headers, RequestBody};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

const KEY: &str = "samples/presign/download.txt";
const BODY: &str = "Line one of the report.\nLine two of the report.\n";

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

    server
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_body(RequestBody::from_string(BODY)),
        )
        .await?;
    println!("server stored {} ({} bytes)", KEY, BODY.len());

    // A HEAD URL lets the client check the object before it commits to a transfer.
    let signed = server
        .presign(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
            PresignOptions::default().with_expires_in(Duration::from_secs(600)),
        )
        .await?;
    let response = http
        .request(signed.method.clone(), &signed.url)
        .headers(http_headers(&signed.signed_headers))
        .send()
        .await?;
    let status = response.status();
    let length: i64 = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok()?.parse().ok())
        .unwrap_or(-1);
    if !status.is_success() || length != BODY.len() as i64 {
        return Err(format!("client head through the url: {status}, length {length}").into());
    }
    println!("client head through the url: {}, length {}", status, length);

    // The response-* fields decide what OSS answers with; a browser saves the
    // download under the name the server chose.
    let signed = server
        .presign(
            &GetObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY)
                .with_response_content_disposition("attachment; filename=\"report.txt\""),
            PresignOptions::default().with_expires_in(Duration::from_secs(600)),
        )
        .await?;
    let response = http
        .request(signed.method.clone(), &signed.url)
        .headers(http_headers(&signed.signed_headers))
        .send()
        .await?;
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let disposition = response
        .headers()
        .get("content-disposition")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let bytes = response.bytes().await?;
    if !status.is_success() || !disposition.contains("report.txt") || bytes != BODY.as_bytes() {
        return Err(format!(
            "client get through the url: {status}, disposition {disposition:?}, body {} bytes {:?}",
            bytes.len(),
            &bytes[..bytes.len().min(24)]
        )
        .into());
    }
    println!("client get through the url: {}", status);
    println!("  content-type: {}", content_type);
    println!("  content-disposition: {}", disposition);
    println!(
        "  body: {} bytes, matching what the server stored",
        bytes.len()
    );

    // The method is part of the signature; a HEAD on a GET URL does not pass.
    let status = http.head(&signed.url).send().await?.status();
    if status.is_success() {
        return Err(format!("a head on the signed get url was accepted: {status}").into());
    }
    println!("client reused the GET url as HEAD: {status}, refused");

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
