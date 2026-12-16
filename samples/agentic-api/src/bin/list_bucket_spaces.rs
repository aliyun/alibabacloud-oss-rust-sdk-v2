//! Demonstrates: List the bucket spaces of an agentic bucket.
//!
//! Run: cargo run --bin list_bucket_spaces -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--prefix <prefix>] [--max-keys <n>] [--continuation-token <token>]
//!
//! `--bucket` is the short name of the parent agentic bucket; the spaces the listing
//! returns carry their own full names.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::ListBucketSpacesRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--prefix <prefix>] [--max-keys <n>] \
             [--continuation-token <token>]",
        );
    }
    let client = common::create_agentic_client(&args);

    match client
        .list_bucket_spaces(&ListBucketSpacesRequest {
            bucket: Some(args.bucket),
            prefix: common::extra_arg("--prefix"),
            max_keys: common::extra_arg("--max-keys").and_then(|v| v.parse::<i32>().ok()),
            continuation_token: common::extra_arg("--continuation-token"),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, prefix: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.prefix()
            );
            for space in result.bucket_spaces() {
                println!(
                    "name: {:?}, location: {:?}, storageClass: {:?}, creationDate: {:?}",
                    space.name, space.location, space.storage_class, space.creation_date
                );
            }
            println!(
                "isTruncated: {}, nextContinuationToken: {:?}",
                result.is_truncated(),
                result.next_continuation_token()
            );
        }
        Err(e) => {
            common::print_error("ListBucketSpaces", &e);
            std::process::exit(1);
        }
    }
}
