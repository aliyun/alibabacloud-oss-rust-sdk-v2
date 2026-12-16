//! Demonstrates: Delete an object from a bucket space.
//!
//! Run: cargo run --bin bucket_space_delete_object -- --region <region> --account-id <id> \
//!          --bucket <space-name> --key <key>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || args.account_id.is_empty()
    {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name> --key <key>");
    }
    let client = common::create_bucket_space_client(&args);

    match client
        .delete_object(&DeleteObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, deleteMarker: {}",
                result.status(),
                common::request_id(result.headers()),
                result.delete_marker()
            );
        }
        Err(e) => {
            common::print_error("DeleteObject on a bucket space", &e);
            std::process::exit(1);
        }
    }
}
