//! Demonstrates: Turn Block Public Access on or off for an agentic bucket.
//!
//! Run: cargo run --bin put_agentic_bucket_public_access_block -- --region <region> \
//!          --account-id <id> --bucket <bucket> [--block <true|false>]
//!
//! A bucket that blocks public access also refuses a public ACL and a policy that
//! grants anonymous access.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::PutAgenticBucketPublicAccessBlockRequest;
use alibabacloud_oss_sdk_rust_v2::models::PublicAccessBlockConfiguration;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket> [--block <true|false>]");
    }
    let client = common::create_agentic_client(&args);
    let block = common::extra_arg("--block")
        .map(|v| v == "true")
        .unwrap_or(true);

    match client
        .put_agentic_bucket_public_access_block(&PutAgenticBucketPublicAccessBlockRequest {
            bucket: Some(args.bucket),
            public_access_block_configuration: Some(PublicAccessBlockConfiguration {
                block_public_access: Some(block),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, blockPublicAccess: {block}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("PutAgenticBucketPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
