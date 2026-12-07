//! Demonstrates: Create a bucket (PutBucket).
//!
//! Run: cargo run --example put_bucket -- --region <region> --bucket <bucket>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::{CreateBucketConfiguration, PutBucketRequest};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .put_bucket(&PutBucketRequest {
            bucket: Some(args.bucket.clone()),
            create_bucket_configuration: Some(CreateBucketConfiguration {
                storage_class: Some("Standard".to_string()),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket created: {}",
                result.status(),
                common::request_id(result.headers()),
                args.bucket
            );
        }
        Err(e) => {
            common::print_error("PutBucket", &e);
            std::process::exit(1);
        }
    }
}
