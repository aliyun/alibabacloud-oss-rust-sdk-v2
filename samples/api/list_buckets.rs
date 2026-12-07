//! Demonstrates: List buckets owned by the requester.
//!
//! Run: cargo run --example list_buckets -- --region <region> [--prefix <prefix>]

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::ListBucketsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() {
        common::print_usage_and_exit("");
    }
    let client = common::create_client(&args);

    match client
        .list_buckets(&ListBucketsRequest {
            prefix: common::extra_arg("--prefix"),
            max_keys: Some(100),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, isTruncated: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.is_truncated()
            );
            for bucket in result.buckets() {
                println!(
                    "name: {:?}, location: {:?}, storageClass: {:?}",
                    bucket.name, bucket.location, bucket.storage_class
                );
            }
        }
        Err(e) => {
            common::print_error("ListBuckets", &e);
            std::process::exit(1);
        }
    }
}
