//! List a bucket using a custom endpoint.

use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str =
        "Usage: custom_endpoint --region <region> --bucket <bucket> --endpoint <endpoint>";
    let (mut region, mut bucket, mut endpoint) = (None, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or(USAGE)?;
        match flag.as_str() {
            "--region" => region = Some(value),
            "--bucket" => bucket = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket), Some(endpoint)) = (region, bucket, endpoint) else {
        return Err(USAGE.into());
    };

    let config = Config::default()
        .with_region(&region)
        .with_endpoint(&endpoint)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    let client = Client::from_config(&config);
    let request = ListObjectsV2Request::default()
        .with_bucket(bucket)
        .with_max_keys(5);
    let result = client.list_objects_v2(&request).await?;
    println!(
        "{} objects, request ID {}",
        result.key_count(),
        result.headers().get("x-oss-request-id").unwrap_or("")
    );
    Ok(())
}
