//! Demonstrates: Turn Block Public Access on or off for a bucket.
//!
//! Run: cargo run --bin put_bucket_public_access_block -- --region <region> --bucket <bucket> \
//!          [--enabled <true|false>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    PublicAccessBlockConfiguration, PutBucketPublicAccessBlockRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--enabled <true|false>]");
    }
    let client = common::create_client(&args);
    // The container carries one flag, and the operation writes the value it is given. Writing
    // false is a flag of its own; the delete takes the container away instead.
    let enabled = common::extra_arg("--enabled").unwrap_or_else(|| "true".to_string());

    match client
        .put_bucket_public_access_block(&PutBucketPublicAccessBlockRequest {
            bucket: Some(args.bucket),
            public_access_block_configuration: Some(PublicAccessBlockConfiguration {
                block_public_access: enabled.parse::<bool>().ok(),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, block public access: {}",
                result.status(),
                common::request_id(result.headers()),
                enabled
            );
        }
        Err(e) => {
            common::print_error("PutBucketPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
