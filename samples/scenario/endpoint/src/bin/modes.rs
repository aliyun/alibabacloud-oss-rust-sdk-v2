//! List a bucket using the selected OSS endpoint mode.

use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: modes --region <region> --bucket <bucket> \
        [--mode public|custom|dual-stack|internal|accelerate|cname|path-style] [--endpoint <endpoint>]";
    let (mut region, mut bucket, mut mode, mut endpoint) = (None, None, None, None);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or(USAGE)?;
        match flag.as_str() {
            "--region" => region = Some(value),
            "--bucket" => bucket = Some(value),
            "--mode" => mode = Some(value),
            "--endpoint" => endpoint = Some(value),
            _ => return Err(USAGE.into()),
        }
    }
    let (Some(region), Some(bucket)) = (region, bucket) else {
        return Err(USAGE.into());
    };
    let mode = mode.as_deref().unwrap_or("public");
    let endpoint = endpoint.as_deref();
    if endpoint.is_some() && !matches!(mode, "custom" | "cname" | "path-style") {
        return Err("--endpoint is only used by custom, cname, and path-style".into());
    }
    if endpoint
        .and_then(|endpoint| endpoint.split_once("://"))
        .is_some_and(|(scheme, _)| !scheme.eq_ignore_ascii_case("https"))
    {
        return Err("the endpoint must use HTTPS".into());
    }

    let config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    let config = match mode {
        "public" => config,
        "dual-stack" => config.with_use_dual_stack_endpoint(true),
        "internal" => config.with_use_internal_endpoint(true),
        "accelerate" => config.with_use_accelerate_endpoint(true),
        "custom" | "cname" => config
            .with_endpoint(
                endpoint.ok_or_else(|| format!("--mode {mode} requires --endpoint <host>"))?,
            )
            .with_use_cname(mode == "cname"),
        "path-style" => {
            let config = config.with_use_path_style(true);
            match endpoint {
                Some(endpoint) => config.with_endpoint(endpoint),
                None => config,
            }
        }
        _ => return Err(format!("unknown endpoint mode: {mode}").into()),
    };

    let client = Client::from_config(&config);
    let request = ListObjectsV2Request::default()
        .with_bucket(bucket)
        .with_max_keys(5);
    let result = client.list_objects_v2(&request).await?;
    println!(
        "{mode}: {} objects, request ID {}",
        result.key_count(),
        result.headers().get("x-oss-request-id").unwrap_or("")
    );
    Ok(())
}
