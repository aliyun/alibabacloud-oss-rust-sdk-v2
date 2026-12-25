use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: write_only_file --region <region> --bucket <bucket> \
        --key <key> --file <path> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut file, mut endpoint) = (None, None, None, None, None);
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
            "--file" => file = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(key), Some(file)) = (region, bucket, key, file) else {
        return Err(USAGE.into());
    };

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let mut source = tokio::fs::File::open(&file).await?;
    let mut object = client.create_writable_object(&bucket, &key)?;
    let result = async {
        let mut buffer = [0; 64 * 1024];
        let mut bytes = 0u64;
        loop {
            let count = source.read(&mut buffer).await?;
            if count == 0 {
                break;
            }
            object.write_all(&buffer[..count]).await?;
            bytes += count as u64;
        }
        // Close without flushing first so a small upload can use one PUT.
        object.shutdown().await?;
        Ok::<_, std::io::Error>(bytes)
    }
    .await;
    match result {
        Ok(bytes) => println!("Uploaded {bytes} bytes from {file} to {key}"),
        Err(err) => {
            if let Err(abort_err) = object.abort().await {
                eprintln!("Could not abort upload for {key}: {abort_err}");
            }
            return Err(err.into());
        }
    }
    Ok(())
}
