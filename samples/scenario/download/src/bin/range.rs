//! Download an OSS byte range to a new local file.

use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::GetObjectRequest;
use futures_util::TryStreamExt;
use tempfile::NamedTempFile;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: range --region <region> --bucket <bucket> \
        --key <key> --range <bytes=START-END> --output <new-path> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut output) = (None, None, None, None);
    let (mut range, mut endpoint) = (None, None);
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
            "--range" => range = Some(value),
            "--output" => output = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key), Some(range), Some(output)) =
        (region, bucket, key, range, output)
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
    let request = GetObjectRequest::default()
        .with_bucket(bucket)
        .with_key(key)
        .with_range(range);
    let mut result = client.get_object(&request).await?;
    if result.status() != 206 || result.content_range().is_empty() {
        return Err("expected an HTTP 206 response with Content-Range".into());
    }

    let path = Path::new(&output);
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let staged = NamedTempFile::new_in(parent)?;
    let mut file = File::from_std(staged.reopen()?);
    while let Some(chunk) = result.body_mut().try_next().await? {
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    drop(file);
    staged.persist_noclobber(path)?;
    println!("Saved {} to {}", result.content_range(), path.display());
    Ok(())
}
