//! Apply a caller-side deadline to an OSS operation, including retry backoff.

use std::error::Error;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: request_timeout --region <region> --bucket <bucket> \
        [--endpoint <endpoint>] [--timeout-ms <ms>]";
    let (mut region, mut bucket, mut endpoint) = (None, None, None);
    let mut timeout_ms = 5_000;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or(USAGE)?;
        match flag.as_str() {
            "--region" => region = Some(value),
            "--bucket" => bucket = Some(value),
            "--endpoint" => endpoint = Some(value),
            "--timeout-ms" => timeout_ms = value.parse::<NonZeroU64>()?.get(),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket)) = (region, bucket) else {
        return Err(USAGE.into());
    };

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let request = ListObjectsV2Request::default()
        .with_bucket(bucket)
        .with_max_keys(5);

    // Unlike a per-attempt timeout, this deadline includes any retries and their backoff.
    let result = tokio::time::timeout(
        Duration::from_millis(timeout_ms),
        client.list_objects_v2(&request),
    )
    .await
    .map_err(|_| format!("ListObjectsV2 exceeded the caller deadline of {timeout_ms} ms"))??;
    println!(
        "Listed {} object(s) within {timeout_ms} ms",
        result.key_count()
    );
    Ok(())
}
