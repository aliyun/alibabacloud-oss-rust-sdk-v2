//! Demonstrates: List the agentic buckets of the account.
//!
//! Run: cargo run --bin list_agentic_buckets -- --region <region> --account-id <id> \
//!          [--max-keys <n>]
//!
//! The listing is service level: it addresses no bucket and needs no expanded name.
//! The account id still has to be set.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::ListAgenticBucketsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> [--max-keys <n>]");
    }
    let client = common::create_agentic_client(&args);

    match client
        .list_agentic_buckets(&ListAgenticBucketsRequest {
            max_keys: common::extra_arg("--max-keys").and_then(|v| v.parse::<i32>().ok()),
            continuation_token: common::extra_arg("--continuation-token"),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, region: {:?}, owner: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.region(),
                result.owner()
            );
            for bucket in result.agentic_buckets() {
                println!(
                    "name: {:?}, storageClass: {:?}, dataRedundancyType: {:?}, createTime: {:?}",
                    bucket.name,
                    bucket.storage_class,
                    bucket.data_redundancy_type,
                    bucket.create_time
                );
            }
            println!(
                "isTruncated: {}, nextContinuationToken: {:?}",
                result.is_truncated(),
                result.next_continuation_token()
            );
        }
        Err(e) => {
            common::print_error("ListAgenticBuckets", &e);
            std::process::exit(1);
        }
    }
}
