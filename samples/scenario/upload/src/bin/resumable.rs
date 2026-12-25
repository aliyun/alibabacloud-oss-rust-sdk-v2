use std::error::Error;
use std::io::SeekFrom;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::fs::CreateOptions;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: resumable --region <region> --bucket <bucket> \
        --key <key> --file <path> [--endpoint <endpoint>]";
    const PART_SIZE: usize = 128 * 1024;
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
    if source.metadata().await?.len() <= PART_SIZE as u64 {
        return Err("use a file larger than 128 KiB so there is data to resume".into());
    }

    let mut first_part = vec![0; PART_SIZE];
    source.read_exact(&mut first_part).await?;
    let options = CreateOptions::default().part_size(PART_SIZE);
    let mut object = client.create_writable_object_with_options(&bucket, &key, &options)?;
    object.write_all(&first_part).await?;
    object.flush().await?;
    let checkpoint = object.checkpoint().ok_or("no multipart checkpoint")?;
    println!(
        "Pausing upload {} for {key} at confirmed offset {}",
        checkpoint.upload_id, checkpoint.offset
    );
    // Do not close or abort: both would make the checkpoint unusable.
    drop(object);

    source.seek(SeekFrom::Start(checkpoint.offset)).await?;
    let mut object = client
        .open_writable_object(&bucket, &key, &checkpoint)
        .await?;
    let remaining = tokio::io::copy(&mut source, &mut object).await?;
    object.shutdown().await?;
    println!("Resumed {key}, sent {remaining} more bytes and completed the upload");
    Ok(())
}
