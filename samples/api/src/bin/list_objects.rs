//! Demonstrates: List objects in a bucket with the original ListObjects API.
//!
//! Run: cargo run --bin list_objects -- --region <region> --bucket <bucket> \
//!          [--prefix <prefix>] [--delimiter <d>] [--marker <key>] [--max-keys <n>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::ListObjectsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(
            " --bucket <bucket> [--prefix <prefix>] [--delimiter <d>] [--marker <key>] [--max-keys <n>]",
        );
    }
    let client = common::create_client(&args);

    let prefix = common::extra_arg("--prefix");
    let delimiter = common::extra_arg("--delimiter");
    let marker = common::extra_arg("--marker");
    let max_keys = common::extra_arg("--max-keys").and_then(|v| v.parse::<i32>().ok());

    match client
        .list_objects(&ListObjectsRequest {
            bucket: Some(args.bucket.clone()),
            prefix,
            delimiter,
            marker,
            max_keys,
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket: {:?}, isTruncated: {}, nextMarker: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.name(),
                result.is_truncated(),
                result.next_marker()
            );
            for object in result.contents() {
                println!(
                    "key: {:?}, size: {:?}, storageClass: {:?}",
                    object.key, object.size, object.storage_class
                );
            }
            for common_prefix in result.common_prefixes() {
                println!("commonPrefix: {:?}", common_prefix.prefix);
            }
        }
        Err(e) => {
            common::print_error("ListObjects", &e);
            std::process::exit(1);
        }
    }
}
