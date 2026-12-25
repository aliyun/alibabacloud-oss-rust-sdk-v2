//! Fetch metadata for two existing objects concurrently with one client.

use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::ServiceError;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::HeadObjectRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: concurrent_head --region <region> --bucket <bucket> \
        --key <key> --other-key <key> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut other_key) = (None, None, None, None);
    let mut endpoint = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or(USAGE)?;
        match flag.as_str() {
            "--region" => region = Some(value),
            "--bucket" => bucket = Some(value),
            "--key" => key = Some(value),
            "--other-key" => other_key = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key), Some(other_key)) = (region, bucket, key, other_key)
    else {
        return Err(USAGE.into());
    };

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let first = HeadObjectRequest::default()
        .with_bucket(&bucket)
        .with_key(&key);
    let second = HeadObjectRequest::default()
        .with_bucket(&bucket)
        .with_key(&other_key);

    // Wait for both read-only requests, even if one fails.
    let (first, second) = tokio::join!(client.head_object(&first), client.head_object(&second));
    let mut failed = false;
    for (key, result) in [(&key, first), (&other_key, second)] {
        match result {
            Ok(result) => println!(
                "{key}: {} bytes, ETag {}, request ID {}",
                result.content_length(),
                result.etag(),
                result.headers().get("x-oss-request-id").unwrap_or(""),
            ),
            Err(err) => {
                if let Some(e) = err.downcast_ref::<ServiceError>() {
                    eprintln!(
                        "HeadObject {key} fail, status: {}, code: {}, message: {}, ec: {}, requestId: {}",
                        e.status_code(),
                        e.error_code(),
                        e.error_message(),
                        e.ec(),
                        e.request_id(),
                    );
                } else {
                    eprintln!("HeadObject {key} fail, error: {err}");
                }
                failed = true;
            }
        }
    }
    if failed {
        return Err("one or more HeadObject requests failed".into());
    }
    Ok(())
}
