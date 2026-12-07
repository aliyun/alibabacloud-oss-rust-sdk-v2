//! Demonstrates: Abort a multipart upload and delete uploaded parts.
//!
//! Run: cargo run --example abort_multipart_upload -- --region <region> --bucket <bucket> --key <key> \
//!          --upload-id <id>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::AbortMultipartUploadRequest;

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
        .abort_multipart_upload(&AbortMultipartUploadRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            upload_id: Some(upload_id.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, upload aborted: {}",
                result.status(),
                common::request_id(result.headers()),
                upload_id
            );
        }
        Err(e) => {
            common::print_error("AbortMultipartUpload", &e);
            std::process::exit(1);
        }
    }
}
