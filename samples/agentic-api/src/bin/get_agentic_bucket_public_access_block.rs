//! Demonstrates: Read the Block Public Access setting of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket_public_access_block -- --region <region> \
//!          --account-id <id> --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketPublicAccessBlockRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket_public_access_block(&GetAgenticBucketPublicAccessBlockRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, blockPublicAccess: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result
                    .public_access_block_configuration
                    .as_ref()
                    .and_then(|configuration| configuration.block_public_access)
            );
        }
        Err(e) => {
            common::print_error("GetAgenticBucketPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
