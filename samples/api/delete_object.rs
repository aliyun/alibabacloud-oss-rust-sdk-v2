//! Demonstrates: Delete an object.
//!
//! Run: cargo run --example delete_object -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, versionId: {:?}, deleteMarker: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.version_id(),
                result.delete_marker()
            );
        }
        Err(e) => {
            common::print_error("DeleteObject", &e);
            std::process::exit(1);
        }
    }
}
