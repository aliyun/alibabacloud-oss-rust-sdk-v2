//! Demonstrates: Copy an existing object as a part of a multipart upload.
//!
//! Run: cargo run --bin upload_part_copy -- --region <region> --bucket <bucket> --key <key> \
//!          --upload-id <id> --source-bucket <sb> --source-key <sk> [--part-number <n>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::UploadPartCopyRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let upload_id = common::extra_arg("--upload-id").unwrap_or_default();
    let source_bucket = common::extra_arg("--source-bucket").unwrap_or_default();
    let source_key = common::extra_arg("--source-key").unwrap_or_default();
    let part_number = common::extra_arg("--part-number")
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(1);
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || upload_id.is_empty()
        || source_bucket.is_empty()
        || source_key.is_empty()
    {
        common::print_usage_and_exit(
            " --bucket <b> --key <k> --upload-id <id> --source-bucket <sb> --source-key <sk> [--part-number <n>]",
        );
    }
    let client = common::create_client(&args);

    match client
        .upload_part_copy(&UploadPartCopyRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            upload_id: Some(upload_id.clone()),
            part_number: Some(part_number),
            source_bucket: Some(source_bucket.clone()),
            source_key: Some(source_key.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, partNumber: {}, etag: {:?}, lastModified: {}",
                result.status(),
                common::request_id(result.headers()),
                part_number,
                result.etag(),
                result
                    .last_modified_time()
                    .map(|time| time.to_rfc3339())
                    .unwrap_or_default()
            );
        }
        Err(e) => {
            common::print_error("UploadPartCopy", &e);
            std::process::exit(1);
        }
    }
}
