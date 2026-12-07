//! Demonstrates: Upload a single part in a multipart upload.
//!
//! Run: cargo run --example upload_part -- --region <region> --bucket <bucket> --key <key> \
//!          --upload-id <id> [--part-number <n>]

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::UploadPartRequest;
use alibabacloud_oss_sdk_rust_v2::RequestBody;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let upload_id = common::extra_arg("--upload-id").unwrap_or_default();
    let part_number = common::extra_arg("--part-number")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(1);
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || upload_id.is_empty()
    {
        common::print_usage_and_exit(
            " --bucket <bucket> --key <key> --upload-id <id> [--part-number <n>]",
        );
    }
    let client = common::create_client(&args);

    let data = "sample part data for upload";
    match client
        .upload_part(&UploadPartRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            upload_id: Some(upload_id.clone()),
            part_number: Some(part_number),
            body: Some(RequestBody::from_string(data.to_string())),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, partNumber: {}, etag: {:?}",
                result.status(),
                common::request_id(result.headers()),
                part_number,
                result.etag()
            );
        }
        Err(e) => {
            common::print_error("UploadPart", &e);
            std::process::exit(1);
        }
    }
}
