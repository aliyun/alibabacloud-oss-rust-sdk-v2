//! Stream GetObject to a new local file and report progress after each write.
//!
//! Run: cargo run --bin download_with_progress -- --region <region> --bucket <bucket> --key <key> --output <path>

use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::GetObjectRequest;
use futures_util::TryStreamExt;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: download_with_progress --region <region> --bucket <bucket> \
        --key <key> --output <path> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut output, mut endpoint) =
        (None, None, None, None, None);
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
            "--output" => output = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key), Some(output)) = (region, bucket, key, output)
    else {
        return Err(USAGE.into());
    };
    let output = Path::new(&output);
    if output.file_name().is_none() {
        return Err(USAGE.into());
    }

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let parent = output
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    // Stage next to the destination so a partial transfer never becomes the output file.
    let staging = tempfile::NamedTempFile::new_in(parent)?;
    let mut file = tokio::fs::File::from_std(staging.reopen()?);

    let request = GetObjectRequest::default()
        .with_bucket(&bucket)
        .with_key(&key);
    let mut result = client.get_object(&request).await?;
    if result.status() != 200 {
        return Err("expected a complete HTTP 200 object response".into());
    }
    let total = u64::try_from(result.content_length()).ok();
    let mut written = 0u64;
    // Rust's GetObject and get_object_to_file do not take a progress callback.
    // Pull a chunk at a time instead, counting bytes only after they are written.
    while let Some(chunk) = result.body_mut().try_next().await? {
        file.write_all(&chunk).await?;
        written += chunk.len() as u64;
        if let Some(total) = total.filter(|&total| total > 0) {
            let percent = written as f64 * 100.0 / total as f64;
            eprint!("\r  {written} / {total} bytes ({percent:.1}%)");
        } else {
            eprint!("\r  {written} bytes");
        }
    }
    if written > 0 {
        eprintln!();
    }
    file.flush().await?;
    drop(file);
    if let Some(total) = total {
        if written != total {
            return Err(format!("download wrote {written} bytes, expected {total}").into());
        }
    }

    // Never truncate an existing destination, including one created during the download.
    staging.persist_noclobber(output)?;
    println!("Downloaded {written} bytes to {}", output.display());
    Ok(())
}
