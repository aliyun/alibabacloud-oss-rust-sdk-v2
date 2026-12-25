//! Tune reqwest using the SDK's preconfigured client builder.

use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;
use alibabacloud_oss_v2::transport::{ReqwestHttpTransport, TransportConfig};
use reqwest::ClientBuilder;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str =
        "Usage: custom_reqwest --region <region> --bucket <bucket> [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut endpoint) = (None, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        if matches!(flag.as_str(), "-h" | "--help") {
            println!("{USAGE}");
            return Ok(());
        }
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
    let (Some(region), Some(bucket)) = (region, bucket) else {
        return Err(USAGE.into());
    };

    let builder: ClientBuilder = ReqwestHttpTransport::to_builder(&TransportConfig::default())?
        .tcp_keepalive_interval(Duration::from_secs(15))
        .tcp_keepalive_retries(3);
    let transport = ReqwestHttpTransport::from_builder(builder)?;

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()))
        .with_http_transport(Arc::new(transport));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let request = ListObjectsV2Request::default()
        .with_bucket(&bucket)
        .with_max_keys(5);
    let result = client.list_objects_v2(&request).await?;
    println!("Listed {} object(s) in {bucket}", result.key_count());
    Ok(())
}
