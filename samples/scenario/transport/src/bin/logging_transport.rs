//! Add per-attempt logging around the SDK's reqwest transport.

use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsV2Request;
use alibabacloud_oss_v2::transport::{
    HttpTransport, RequestMessage, RequestOptions, ReqwestHttpTransport, ResponseMessage,
    TransportConfig,
};
use async_trait::async_trait;

struct LoggingTransport {
    inner: ReqwestHttpTransport,
}

#[async_trait]
impl HttpTransport for LoggingTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn Error + Send + Sync>> {
        let result = self.inner.send(request, options).await;
        // URLs and headers can carry credentials; log only method and status.
        let method = &request.method;
        match &result {
            Ok(response) => eprintln!("HTTP {method} -> {}", response.status.as_u16()),
            Err(_) => eprintln!("HTTP {method} -> transport error"),
        }
        result
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str =
        "Usage: logging_transport --region <region> --bucket <bucket> [--endpoint <endpoint>]";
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

    let transport = LoggingTransport {
        inner: ReqwestHttpTransport::from_config(&TransportConfig::default())?,
    };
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
