//! Demonstrates: Delete a bucket space.
//!
//! Run: cargo run --bin bucket_space_delete_bucket -- --region <region> --account-id <id> \
//!          --bucket <space-name>
//!
//! The space has to be empty first, and it needs no disable step: the delete releases
//! it.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name>");
    }
    let client = common::create_bucket_space_client(&args);

    match client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(args.bucket.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, space deleted: {}",
                result.status(),
                common::request_id(result.headers()),
                args.bucket
            );
        }
        Err(e) => {
            common::print_error("DeleteBucket of a bucket space", &e);
            std::process::exit(1);
        }
    }
}
