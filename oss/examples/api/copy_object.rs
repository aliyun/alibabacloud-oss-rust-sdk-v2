//! Demonstrates: Copy an object to another key in the same or another bucket.
//!
//! Run: cargo run --example copy_object -- --region <region> --bucket <bucket> --key <key> \
//!          --source-bucket <sb> --source-key <sk>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::CopyObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let source_bucket = common::extra_arg("--source-bucket").unwrap_or_default();
    let source_key = common::extra_arg("--source-key").unwrap_or_default();
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || source_bucket.is_empty()
        || source_key.is_empty()
    {
        common::print_usage_and_exit(
            " --bucket <bucket> --key <key> --source-bucket <sb> --source-key <sk>",
        );
    }
    let client = common::create_client(&args);

    match client
        .copy_object(&CopyObjectRequest {
            bucket: args.bucket.clone(),
            key: args.key.clone(),
            copy_source: format!("/{}/{}", source_bucket, source_key),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, etag: {:?}, lastModified: {:?}",
                result.common.status,
                common::request_id(&result.common),
                result.etag,
                result.last_modified
            );
        }
        Err(e) => {
            common::print_error("CopyObject", &e);
            std::process::exit(1);
        }
    }
}
