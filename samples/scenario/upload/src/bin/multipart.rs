use std::error::Error;
use std::sync::Arc;

use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{
    AbortMultipartUploadRequest, CompleteMultipartUpload, CompleteMultipartUploadRequest,
    InitiateMultipartUploadRequest, Part, UploadPartRequest,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    const USAGE: &str = "Usage: multipart --region <region> --bucket <bucket> \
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
    let initiated = client
        .initiate_multipart_upload(
            &InitiateMultipartUploadRequest::default()
                .with_bucket(&bucket)
                .with_key(&key),
        )
        .await?;
    let upload_id = initiated.upload_id();

    let result = async {
        let mut parts = Vec::new();
        // OSS requires at least 100 KiB for every part except the last.
        for (part_number, data) in [(1, vec![b'a'; 128 * 1024]), (2, vec![b'b'; 1024])] {
            let part = client
                .upload_part(
                    &UploadPartRequest::default()
                        .with_bucket(&bucket)
                        .with_key(&key)
                        .with_upload_id(upload_id)
                        .with_part_number(part_number)
                        .with_body(RequestBody::from_bytes(data)),
                )
                .await?;
            parts.push(Part {
                part_number: Some(part_number),
                etag: Some(part.etag().to_owned()),
                ..Default::default()
            });
        }
        client
            .complete_multipart_upload(&CompleteMultipartUploadRequest {
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                upload_id: Some(upload_id.to_owned()),
                complete_multipart_upload: Some(CompleteMultipartUpload { parts }),
                ..Default::default()
            })
            .await
    }
    .await;

    match result {
        Ok(completed) => println!("Completed upload to {key}; ETag: {}", completed.etag()),
        Err(err) => {
            if let Err(abort_err) = client
                .abort_multipart_upload(
                    &AbortMultipartUploadRequest::default()
                        .with_bucket(&bucket)
                        .with_key(&key)
                        .with_upload_id(upload_id),
                )
                .await
            {
                eprintln!("Could not abort multipart upload {upload_id} for {key}: {abort_err}");
            }
            return Err(err);
        }
    }
    Ok(())
}
