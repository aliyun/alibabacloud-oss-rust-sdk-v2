//! Demonstrates: List the object versions and delete markers of a bucket.
//!
//! Run: cargo run --bin list_object_versions -- --region <region> --bucket <bucket> \
//!          [--prefix <prefix>] [--delimiter <d>] [--max-keys <n>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::ListObjectVersionsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(
            " --bucket <bucket> [--prefix <prefix>] [--delimiter <d>] [--max-keys <n>]",
        );
    }
    let client = common::create_client(&args);

    let prefix = common::extra_arg("--prefix");
    let delimiter = common::extra_arg("--delimiter");
    let max_keys = common::extra_arg("--max-keys").and_then(|v| v.parse::<i32>().ok());

    match client
        .list_object_versions(&ListObjectVersionsRequest {
            bucket: Some(args.bucket.clone()),
            prefix,
            delimiter,
            max_keys,
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket: {:?}, isTruncated: {}, nextKeyMarker: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.name(),
                result.is_truncated(),
                result.next_key_marker()
            );
            for version in result.versions() {
                println!(
                    "version: key: {:?}, versionId: {:?}, isLatest: {:?}, size: {:?}, lastModified: {:?}",
                    version.key,
                    version.version_id,
                    version.is_latest,
                    version.size,
                    version.last_modified.map(|time| time.to_rfc3339())
                );
            }
            for marker in result.delete_markers() {
                println!(
                    "deleteMarker: key: {:?}, versionId: {:?}, isLatest: {:?}",
                    marker.key, marker.version_id, marker.is_latest
                );
            }
            for common_prefix in result.common_prefixes() {
                println!("commonPrefix: {:?}", common_prefix.prefix);
            }
        }
        Err(e) => {
            common::print_error("ListObjectVersions", &e);
            std::process::exit(1);
        }
    }
}
