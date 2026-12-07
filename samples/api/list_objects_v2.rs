//! Demonstrates: List objects in a bucket with ListObjectsV2.
//!
//! Run: cargo run --example list_objects_v2 -- --region <region> --bucket <bucket> \
//!          [--prefix <prefix>] [--max-keys <n>]

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--prefix <prefix>] [--max-keys <n>]");
    }
    let client = common::create_client(&args);

    let prefix = common::extra_arg("--prefix");
    let max_keys = common::extra_arg("--max-keys").and_then(|v| v.parse::<i32>().ok());

    match client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(args.bucket.clone()),
            prefix,
            max_keys,
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket: {:?}, keyCount: {:?}, isTruncated: {}",
                result.status(),
                common::request_id(result.headers()),
                result.name(),
                result.key_count(),
                result.is_truncated()
            );
            for object in result.contents() {
                println!("key: {:?}, size: {:?}", object.key, object.size);
            }
        }
        Err(e) => {
            common::print_error("ListObjectsV2", &e);
            std::process::exit(1);
        }
    }
}
