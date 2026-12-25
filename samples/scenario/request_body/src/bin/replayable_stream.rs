use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::PutObjectRequest;
use alibabacloud_oss_v2::{ByteContent, ByteStream};
use bytes::Bytes;
use futures_util::stream;

struct Records {
    count: u32,
}

impl ByteContent for Records {
    fn content_length(&self) -> Option<u64> {
        Some(u64::from(self.count) * 11)
    }

    fn is_one_shot(&self) -> bool {
        false
    }

    fn span_source(&self) -> ByteStream {
        // Create a fresh iterator so each attempt starts with the same first record.
        ByteStream::new(stream::iter(
            (0..self.count).map(|id| Ok(Bytes::from(format!("{id:010}\n")))),
        ))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: replayable_stream --region <region> --bucket <bucket> \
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
    let result = client
        .put_object(
            &PutObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(&key)
                .with_body(Arc::new(Records { count: 1_000 })),
        )
        .await?;
    println!("Uploaded {key}; ETag: {}", result.etag());
    Ok(())
}
