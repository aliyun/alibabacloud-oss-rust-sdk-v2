//! Use ReadOnlyFile for automatic in-process read recovery and optional concurrent Range prefetch.

use std::error::Error;
use std::io;
use std::path::Path;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::fs::OpenOptions;
use alibabacloud_oss_v2::utils::Crc64;
use tempfile::NamedTempFile;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: read_only_file --region <region> --bucket <bucket> \
        --key <key> --output <new-path> [--endpoint <endpoint>] [--version-id <id>] [--prefetch]";
    let (mut region, mut bucket, mut key, mut output) = (None, None, None, None);
    let (mut endpoint, mut version_id) = (None, None);
    let mut prefetch = false;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        if flag == "--prefetch" {
            prefetch = true;
            continue;
        }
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
            "--version-id" => version_id = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key), Some(output)) = (region, bucket, key, output)
    else {
        return Err(USAGE.into());
    };
    let path = Path::new(&output);
    match path.symlink_metadata() {
        Ok(_) => return Err(format!("destination already exists: {}", path.display()).into()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let mut options = OpenOptions::default();
    if let Some(version_id) = version_id {
        options = options.version_id(&version_id);
    }
    if prefetch {
        options = options
            .enable_prefetch(true)
            .chunk_size(4 * 1024 * 1024)
            .prefetch_num(3)
            .prefetch_threshold(0);
    }

    let mut object = client
        .open_object_with_options(&bucket, &key, &options)
        .await?;
    let metadata = object.metadata();
    if metadata.etag().is_none_or(str::is_empty) {
        return Err("HEAD did not report an ETag; refusing to resume without it".into());
    }
    // A range response does not report the whole-object CRC-64.
    let expected_crc = metadata
        .headers()
        .get("x-oss-hash-crc64ecma")
        .ok_or("HEAD did not report a whole-object CRC-64")?
        .parse::<u64>()?;

    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let staged = NamedTempFile::new_in(parent)?;
    let mut file = File::from_std(staged.as_file().try_clone()?);
    let mut buffer = vec![0; 128 * 1024];
    let mut crc = Crc64::new();
    let mut written = 0;
    const PROGRESS_STEP: u64 = 8 * 1024 * 1024;
    let mut next_progress = PROGRESS_STEP;

    loop {
        let count = object.read(&mut buffer).await?;
        if count == 0 {
            break;
        }
        let chunk = &buffer[..count];
        file.write_all(chunk).await?;
        written += count as u64;
        crc.update(chunk);
        if written >= next_progress {
            eprintln!("Downloaded {written} bytes");
            next_progress = written.saturating_add(PROGRESS_STEP);
        }
    }
    let actual_crc = crc.sum64();
    if actual_crc != expected_crc {
        return Err(
            format!("CRC-64 mismatch: read {actual_crc}, OSS reported {expected_crc}").into(),
        );
    }

    file.flush().await?;
    drop(file);
    staged.persist_noclobber(path)?;
    println!(
        "Saved {written} bytes to {} (CRC-64: {expected_crc})",
        path.display()
    );
    Ok(())
}
