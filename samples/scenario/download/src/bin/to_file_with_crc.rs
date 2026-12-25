//! Stream an OSS object to a new file and verify its CRC-64.

use std::error::Error;
use std::io;
use std::path::Path;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::GetObjectRequest;
use alibabacloud_oss_v2::utils::Crc64;
use futures_util::io::{AsyncRead, AsyncReadExt};
use tempfile::NamedTempFile;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: to_file_with_crc --region <region> --bucket <bucket> \
        --key <key> --output <new-path> [--endpoint <endpoint>]";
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
    let request = GetObjectRequest::default()
        .with_bucket(bucket)
        .with_key(key);
    let mut object = client.get_object(&request).await?;
    if object.status() != 200 || !object.content_range().is_empty() {
        return Err("expected a complete HTTP 200 object response".into());
    }
    let expected_crc = object
        .hash_crc64()
        .parse::<u64>()
        .map_err(|_| "missing or invalid x-oss-hash-crc64ecma")?;

    let written = copy_verified(object.take_body().into_async_read(), path, expected_crc).await?;
    println!(
        "Saved {written} bytes to {} (CRC-64: {expected_crc})",
        path.display()
    );
    Ok(())
}

async fn copy_verified(
    mut reader: impl AsyncRead + Unpin,
    destination: &Path,
    expected_crc: u64,
) -> Result<u64, Box<dyn Error + Send + Sync>> {
    let parent = destination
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
        let count = reader.read(&mut buffer).await?;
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
    staged.persist_noclobber(destination)?;
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use alibabacloud_oss_v2::utils::calc_crc64;

    #[tokio::test]
    async fn publishes_only_a_verified_download() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output");
        let data = vec![0x5a; 128 * 1024 + 1];
        let crc = calc_crc64(0, &data);
        assert!(
            copy_verified(data.as_slice(), &path, crc ^ 1)
                .await
                .is_err()
        );
        assert_eq!(dir.path().read_dir().unwrap().count(), 0);
        let written = copy_verified(data.as_slice(), &path, crc).await.unwrap();
        assert_eq!(written, data.len() as u64);
        assert_eq!(std::fs::read(path).unwrap(), data);
    }

    #[tokio::test]
    async fn publish_cannot_clobber_an_existing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output");
        std::fs::write(&path, b"existing data").unwrap();
        let data = b"new data".as_slice();
        let crc = calc_crc64(0, data);
        assert!(copy_verified(data, &path, crc).await.is_err());
        assert_eq!(std::fs::read(path).unwrap(), b"existing data");
        assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    }
}
