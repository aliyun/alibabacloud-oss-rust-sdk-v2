use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::AppendObjectRequest;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: append --region <region> --bucket <bucket> \
        --key <new-key> [--endpoint <endpoint>]";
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
    let mut position = 0;
    let mut crc64 = 0;
    let records: [&[u8]; 2] = [b"first record\n", b"second record\n"];
    for record in records {
        // Carry both values forward so the SDK can verify the CRC64 of the whole object.
        let result = client
            .append_object(&AppendObjectRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                position: Some(position),
                init_hash_crc64: Some(crc64),
                body: Some(RequestBody::from_bytes(record)),
                ..Default::default()
            })
            .await?;
        position = result.next_position();
        crc64 = result.hash_crc64_as_u64();
    }
    println!("Appended to {key}; next position: {position}; CRC64: {crc64}");
    Ok(())
}
