//! List a bucket using a bare endpoint host and an explicit HTTPS endpoint.

use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str =
        "Usage: custom_endpoint --region <region> --bucket <bucket> --endpoint <host>";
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
    let (scheme, host) = endpoint.split_once("://").unwrap_or(("https", &endpoint));
    let host = host.trim_end_matches('/');
    if !scheme.eq_ignore_ascii_case("https")
        || host.is_empty()
        || host.contains(['/', '\\', '?', '#', '@'])
    {
        return Err(
            "--endpoint must be a host or an HTTPS URL with no path, query, or user info".into(),
        );
    }

    let explicit = format!("https://{host}");
    let config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    let request = ListObjectsV2Request::default()
        .with_bucket(bucket)
        .with_max_keys(5);

    // An explicit HTTPS scheme takes precedence even when disable_ssl is true.
    for (label, endpoint, disable_ssl) in [
        ("bare host", host, false),
        ("explicit HTTPS with disable_ssl", explicit.as_str(), true),
    ] {
        let client = Client::from_config(
            &config
                .clone()
                .with_endpoint(endpoint)
                .with_disable_ssl(disable_ssl),
        );
        let result = client.list_objects_v2(&request).await?;
        println!(
            "{label}: {} objects, request ID {}",
            result.key_count(),
            result.headers().get("x-oss-request-id").unwrap_or("")
        );
    }
    Ok(())
}
