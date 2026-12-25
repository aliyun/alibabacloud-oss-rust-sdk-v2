//! Download a whole OSS object with Client::get_object_to_file.

use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::GetObjectRequest;
use tempfile::NamedTempFile;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: to_file --region <region> --bucket <bucket> \
        --key <key> --output <new-path> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut output) = (None, None, None, None);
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
            "--output" => output = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key), Some(output)) = (region, bucket, key, output)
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
    let mut request = GetObjectRequest::default()
        .with_bucket(bucket)
        .with_key(key);
    let path = Path::new(&output);
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    // get_object_to_file truncates its destination; stage the download before publishing it.
    let staged = NamedTempFile::new_in(parent)?;
    client
        .get_object_to_file(&mut request, staged.path())
        .await?;
    staged.persist_noclobber(path)?;
    println!("Downloaded to {}", path.display());
    Ok(())
}
