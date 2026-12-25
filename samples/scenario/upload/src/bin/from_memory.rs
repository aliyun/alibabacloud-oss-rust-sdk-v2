use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::PutObjectRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: from_memory --region <region> --bucket <bucket> \
        --key <key> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut key, mut endpoint) = (None, None, None, None);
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
    let data: &[u8] = b"Hello from the OSS Rust SDK!\n";
    let result = client
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key)
                .with_content_type("text/plain; charset=utf-8")
                .with_body(RequestBody::from_bytes(data)),
        )
        .await?;
    println!(
        "Uploaded {} bytes to {key}; ETag: {}",
        data.len(),
        result.etag()
    );
    Ok(())
}
