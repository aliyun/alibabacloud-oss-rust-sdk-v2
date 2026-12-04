//! Demonstrates: Create a bucket.
//!
//! Run: cargo run --example create_bucket -- --region <region> --bucket <bucket>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::CreateBucketRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .create_bucket(&CreateBucketRequest {
            bucket: args.bucket.clone(),
            storage_class: "Standard".to_string(),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket created: {}",
                result.common.status,
                common::request_id(&result.common),
                args.bucket
            );
        }
        Err(e) => {
            common::print_error("CreateBucket", &e);
            std::process::exit(1);
        }
    }
}
