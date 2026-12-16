//! Demonstrates: List the objects of a bucket space with ListObjectsV2.
//!
//! Run: cargo run --bin bucket_space_list_objects_v2 -- --region <region> --account-id <id> \
//!          --bucket <space-name> [--prefix <prefix>] [--max-keys <n>]

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <space-name> [--prefix <prefix>] [--max-keys <n>]",
        );
    }
    let client = common::create_bucket_space_client(&args);

    match client
        .list_objects_v2(&ListObjectsV2Request {
            bucket: Some(args.bucket),
            prefix: common::extra_arg("--prefix"),
            max_keys: common::extra_arg("--max-keys").and_then(|v| v.parse::<i32>().ok()),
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
            common::print_error("ListObjectsV2 on a bucket space", &e);
            std::process::exit(1);
        }
    }
}
