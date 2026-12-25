//! Demonstrates: a server drives a multipart upload whose parts an uncredentialed client uploads through presigned URLs.
//!
//! Run: cargo run --bin multipart_upload -- --region <region> --bucket <bucket>

use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::Headers;
use alibabacloud_oss_v2::client::{Client, PresignOptions};
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{
    AbortMultipartUploadRequest, CompleteMultipartUpload, CompleteMultipartUploadRequest,
    HeadObjectRequest, InitiateMultipartUploadRequest, ListMultipartUploadsRequest, Part,
    UploadPartRequest,
};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

const KEY: &str = "samples/presign/multipart.bin";
const ABORTED_KEY: &str = "samples/presign/aborted.bin";
const PART_SIZES: [usize; 2] = [200 * 1024, 1024];

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut region = String::new();
    let mut bucket = String::new();
    let mut endpoint = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--region" => region = args.next().unwrap_or_default(),
            "--bucket" => bucket = args.next().unwrap_or_default(),
            "--endpoint" => endpoint = args.next().unwrap_or_default(),
            "--key" => {
                // This example uses fixed keys; consume the legacy option's value.
                args.next();
            }
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() {
        eprintln!("Usage: <sample> --region <region> --bucket <bucket> [--endpoint <endpoint>]");
        std::process::exit(1);
    }

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let server = Client::from_config(&config);
    let http = reqwest::Client::new();

    // The server owns the transaction: it initiates the upload and completes it.
    let init = server
        .initiate_multipart_upload(
            &InitiateMultipartUploadRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await?;
    let upload_id = init.upload_id().to_string();
    println!("server initiated {}, uploadId {}", KEY, upload_id);

    // The client needs no signing credentials. Each URL contains the object key,
    // upload ID and part number, and authorizes only that part upload.
    let mut parts = Vec::new();
    for (index, size) in PART_SIZES.iter().enumerate() {
        let part_number = (index + 1) as i32;
        let signed = server
            .presign(
                &UploadPartRequest::default()
                    .with_bucket(&bucket)
                    .with_key(KEY)
                    .with_upload_id(&upload_id)
                    .with_part_number(part_number),
                PresignOptions::default().with_expires_in(Duration::from_secs(3600)),
            )
            .await?;
        let response = http
            .request(signed.method.clone(), &signed.url)
            .headers(http_headers(&signed.signed_headers))
            .body(vec![b'x'; *size])
            .send()
            .await?;
        let status = response.status();
        let etag = response
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        response.bytes().await?;
        if !status.is_success() || etag.is_empty() {
            return Err(format!(
                "client uploaded part {part_number} of {size} bytes: {status}, etag {etag:?}"
            )
            .into());
        }
        println!(
            "client uploaded part {} of {} bytes: {}, etag {}",
            part_number, size, status, etag
        );
        parts.push(Part {
            part_number: Some(part_number),
            etag: Some(etag),
            ..Default::default()
        });
    }

    // Only the etags travel back, and the server finishes the upload.
    let completed = server
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: Some(bucket.clone()),
            key: Some(KEY.to_string()),
            upload_id: Some(upload_id.clone()),
            complete_multipart_upload: Some(CompleteMultipartUpload { parts }),
            ..Default::default()
        })
        .await?;
    let total: i64 = PART_SIZES.iter().map(|size| *size as i64).sum();
    if completed.etag().is_empty() {
        return Err(format!(
            "server completed the upload, status {}, etag {:?}",
            completed.status(),
            completed.etag()
        )
        .into());
    }
    println!(
        "server completed the upload, status {}, etag {}",
        completed.status(),
        completed.etag()
    );

    let head = server
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&bucket)
                .with_key(KEY),
        )
        .await?;
    if head.content_length() != total {
        return Err(format!(
            "server reads back {} bytes, expected {total}",
            head.content_length()
        )
        .into());
    }
    println!("server reads back {} bytes", head.content_length());

    // A presigned Abort URL lets the client clean up an upload it abandons. Abort
    // always carries Content-MD5, and that header is inside the signature.
    let init = server
        .initiate_multipart_upload(
            &InitiateMultipartUploadRequest::default()
                .with_bucket(&bucket)
                .with_key(ABORTED_KEY),
        )
        .await?;
    let signed = server
        .presign(
            &AbortMultipartUploadRequest::default()
                .with_bucket(&bucket)
                .with_key(ABORTED_KEY)
                .with_upload_id(init.upload_id()),
            PresignOptions::default().with_expires_in(Duration::from_secs(600)),
        )
        .await?;
    for (name, value) in signed.signed_headers.iter() {
        println!("  abort needs {}: {}", name, value);
    }
    let status = http
        .request(signed.method.clone(), &signed.url)
        .headers(http_headers(&signed.signed_headers))
        .send()
        .await?
        .status();
    if !status.is_success() {
        return Err(format!("client abort through the url: {status}").into());
    }
    println!(
        "client aborted the second upload through its url: {}",
        status
    );

    let listed = server
        .list_multipart_uploads(
            &ListMultipartUploadsRequest::default()
                .with_bucket(&bucket)
                .with_prefix(ABORTED_KEY),
        )
        .await?;
    if listed
        .uploads()
        .iter()
        .any(|upload| upload.upload_id.as_deref() == Some(init.upload_id()))
    {
        return Err(format!("{} is still an upload in progress", init.upload_id()).into());
    }
    println!("server lists no upload left on {}", ABORTED_KEY);

    Ok(())
}

fn http_headers(headers: &Headers) -> HeaderMap {
    headers
        .iter()
        .filter_map(|(name, value)| {
            Some((
                HeaderName::from_bytes(name.as_bytes()).ok()?,
                HeaderValue::from_str(value).ok()?,
            ))
        })
        .collect()
}
