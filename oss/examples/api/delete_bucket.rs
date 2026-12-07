//! Demonstrates: Delete an empty bucket.
//!
//! Run: cargo run --example delete_bucket -- --region <region> --bucket <bucket>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .delete_bucket(&DeleteBucketRequest {
            bucket: Some(args.bucket.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket deleted: {}",
                result.status(),
                common::request_id(result.headers()),
                args.bucket
            );
        }
        Err(e) => {
            common::print_error("DeleteBucket", &e);
            std::process::exit(1);
        }
    }
}
