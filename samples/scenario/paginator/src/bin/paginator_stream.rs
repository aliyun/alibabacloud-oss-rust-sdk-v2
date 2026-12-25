use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;
use alibabacloud_oss_v2::paginator::Paginator;
use futures_util::TryStreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: paginator_stream --region <region> --bucket <bucket> \
        [--endpoint <endpoint>]";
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
    let (Some(region), Some(bucket)) = (region, bucket) else {
        return Err(USAGE.into());
    };

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if let Some(endpoint) = endpoint {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let mut paginator = client.paginator(
        ListObjectsV2Request::default()
            .with_bucket(bucket)
            .with_max_keys(1),
    );

    let first = {
        let mut pages = paginator.stream();
        pages.try_next().await?
    }; // Dropping the stream releases its borrow without resetting the cursor.
    if let Some(first) = first {
        println!(
            "First page from the stream: {} object(s)",
            first.contents().len()
        );
    }
    if paginator.has_next() {
        let next = paginator.next_page().await?;
        println!(
            "Next page from the same paginator: {} object(s)",
            next.contents().len()
        );
    } else {
        println!("No next page; use a bucket with at least two objects to see continuation");
    }
    Ok(())
}
