//! Abort a task consuming a real OSS download without cancelling the shared client.

use std::error::Error;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::GetObjectRequest;
use futures_util::TryStreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: cancel_inflight_request --region <region> --bucket <bucket> \
        --key <key> [--endpoint <endpoint>] [--cancel-after-ms <ms>]";
    let (mut region, mut bucket, mut key, mut endpoint) = (None, None, None, None);
    let mut cancel_after_ms = 100;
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
            "--endpoint" => endpoint = Some(value),
            "--cancel-after-ms" => cancel_after_ms = value.parse::<NonZeroU64>()?.get(),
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
    // Start the timer only after OSS has responded to the request.
    let mut object = client.get_object(&request).await?;
    let mut body = object.take_body();
    let mut task = tokio::spawn(async move {
        let mut bytes = 0;
        while let Some(chunk) = body.try_next().await? {
            bytes += chunk.len() as u64;
        }
        Ok::<_, Box<dyn Error + Send + Sync>>(bytes)
    });

    let outcome = tokio::select! {
        outcome = &mut task => outcome,
        _ = tokio::time::sleep(Duration::from_millis(cancel_after_ms)) => {
            task.abort();
            task.await
        }
    };
    match outcome {
        Ok(bytes) => println!("Download finished before cancellation: {} bytes", bytes?),
        Err(err) if err.is_cancelled() => {
            println!("Cancelled the download task after {cancel_after_ms} ms");
        }
        Err(err) => return Err(err.into()),
    }
    Ok(())
}
