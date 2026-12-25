//! Compare retry policies with a read-only ListObjectsV2 request to OSS.

use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;
use alibabacloud_oss_v2::retry::{EqualJitterBackoff, FixedDelayBackoff, NopRetryer, Standard};

type SampleError = Box<dyn Error + Send + Sync>;

const USAGE: &str = "Usage: custom_retry_strategy --region <region> --bucket <bucket> \
    [--endpoint <endpoint>] [--strategy fixed|equal-jitter|no-retry|op-attempts]\n\
    The default strategy is fixed. Use an existing bucket you have permission to list.\n\
    Set OSS_ACCESS_KEY_ID and OSS_ACCESS_KEY_SECRET, plus OSS_SESSION_TOKEN for temporary credentials.";

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), SampleError> {
    let mut region = None;
    let mut bucket = None;
    let mut endpoint = None;
    let mut strategy = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = match flag.as_str() {
            "--region" => &mut region,
            "--bucket" => &mut bucket,
            "--endpoint" => &mut endpoint,
            "--strategy" => &mut strategy,
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {flag}\n{USAGE}").into()),
        };
        *value = Some(
            args.next()
                .filter(|arg| !arg.is_empty() && !arg.starts_with('-'))
                .ok_or_else(|| format!("Missing value for {flag}\n{USAGE}"))?,
        );
    }
    let (Some(region), Some(bucket)) = (region, bucket) else {
        return Err(USAGE.into());
    };
    let strategy = strategy.as_deref().unwrap_or("fixed");

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }

    let standard = Standard::new().with_max_attempts(3);
    let mut options = OperationOptions::default();
    let config = match strategy {
        "fixed" => {
            let backoff = FixedDelayBackoff::new(Duration::from_millis(25));
            config.with_retryer(Arc::new(standard.with_backoff(Box::new(backoff))))
        }
        "equal-jitter" => {
            let backoff =
                EqualJitterBackoff::new(Duration::from_millis(25), Duration::from_millis(250));
            config.with_retryer(Arc::new(standard.with_backoff(Box::new(backoff))))
        }
        "no-retry" => config.with_retryer(Arc::new(NopRetryer::new())),
        "op-attempts" => {
            // The limit includes the initial attempt and applies only to this operation.
            options = options.with_retry_max_attempts(2);
            config
        }
        _ => return Err(format!("Unknown strategy: {strategy}\n{USAGE}").into()),
    };

    let client = Client::from_config(&config);
    let request = ListObjectsV2Request::default()
        .with_bucket(&bucket)
        .with_max_keys(5);
    let result = client
        .list_objects_v2_with_options(&request, options)
        .await?;
    println!("{strategy}: {} keys returned", result.key_count());
    Ok(())
}
