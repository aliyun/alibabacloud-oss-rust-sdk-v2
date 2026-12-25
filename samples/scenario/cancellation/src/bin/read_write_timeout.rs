use std::error::Error;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::{Duration, Instant};

use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::GetObjectRequest;
use futures_util::TryStreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: read_write_timeout --region <region> --bucket <bucket> \
        --key <key> [--read-write-timeout-ms <ms>] [--timeout-ms <ms>] [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut endpoint) = (None, None, None, None);
    let mut read_write_timeout_ms = 1_000;
    let mut timeout_ms = 30_000;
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
            "--read-write-timeout-ms" => read_write_timeout_ms = value.parse::<NonZeroU64>()?.get(),
            "--timeout-ms" => timeout_ms = value.parse::<NonZeroU64>()?.get(),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key)) = (region, bucket, key) else {
        return Err(USAGE.into());
    };

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let request = GetObjectRequest::default()
        .with_bucket(bucket)
        .with_key(key);
    let options = OperationOptions::default()
        .with_read_write_timeout(Duration::from_millis(read_write_timeout_ms))
        .with_timeout(Duration::from_millis(timeout_ms));

    println!("Read/write timeout: {read_write_timeout_ms} ms; attempt timeout: {timeout_ms} ms");
    let start = Instant::now();
    let mut result = client.get_object_with_options(&request, options).await?;
    let mut body = result.take_body();
    let mut bytes = 0;
    while let Some(chunk) = body.try_next().await? {
        bytes += chunk.len() as u64;
    }
    println!("Downloaded {bytes} bytes in {:?}", start.elapsed());
    Ok(())
}
