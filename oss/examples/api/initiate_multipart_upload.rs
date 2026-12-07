//! Demonstrates: Initiate a multipart upload and print the upload id.
//!
//! Run: cargo run --example initiate_multipart_upload -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::InitiateMultipartUploadRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .initiate_multipart_upload(&InitiateMultipartUploadRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, uploadId: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.upload_id()
            );
        }
        Err(e) => {
            common::print_error("InitiateMultipartUpload", &e);
            std::process::exit(1);
        }
    }
}
