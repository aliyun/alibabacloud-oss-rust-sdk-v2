//! Demonstrates: List uploaded parts of a multipart upload.
//!
//! Run: cargo run --example list_parts -- --region <region> --bucket <bucket> --key <key> \
//!          --upload-id <id>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::ListPartsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let upload_id = common::extra_arg("--upload-id").unwrap_or_default();
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || upload_id.is_empty()
    {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> --upload-id <id>");
    }
    let client = common::create_client(&args);

    match client
        .list_parts(&ListPartsRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            upload_id: Some(upload_id.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, uploadId: {:?}, isTruncated: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.upload_id(),
                result.is_truncated()
            );
            for part in result.parts() {
                println!(
                    "partNumber: {:?}, size: {:?}, etag: {:?}",
                    part.part_number, part.size, part.etag
                );
            }
        }
        Err(e) => {
            common::print_error("ListParts", &e);
            std::process::exit(1);
        }
    }
}
