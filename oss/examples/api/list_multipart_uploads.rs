//! Demonstrates: List all ongoing multipart uploads in a bucket.
//!
//! Run: cargo run --example list_multipart_uploads -- --region <region> --bucket <bucket> \
//!          [--prefix <prefix>]

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::ListMultipartUploadsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--prefix <prefix>]");
    }
    let client = common::create_client(&args);

    match client
        .list_multipart_uploads(&ListMultipartUploadsRequest {
            bucket: Some(args.bucket.clone()),
            prefix: common::extra_arg("--prefix"),
            max_uploads: Some(100),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket: {:?}, isTruncated: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.bucket(),
                result.is_truncated()
            );
            for upload in result.uploads() {
                println!(
                    "key: {:?}, uploadId: {:?}, initiated: {:?}",
                    upload.key, upload.upload_id, upload.initiated
                );
            }
        }
        Err(e) => {
            common::print_error("ListMultipartUploads", &e);
            std::process::exit(1);
        }
    }
}
