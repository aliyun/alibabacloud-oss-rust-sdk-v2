//! Demonstrates: Enable or disable an agentic bucket.
//!
//! Run: cargo run --bin put_agentic_bucket_status -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--status <Enabled|Disabled>]
//!
//! Disabling is the first half of the deletion. A delete that follows a disable lands
//! on `AgenticBucketNotReady`.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketStatus, PutAgenticBucketStatusRequest};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--status <Enabled|Disabled>]",
        );
    }
    let client = common::create_agentic_client(&args);
    let status = common::extra_arg("--status").unwrap_or_else(|| "Disabled".to_string());

    match client
        .put_agentic_bucket_status(&PutAgenticBucketStatusRequest {
            bucket: Some(args.bucket),
            agentic_bucket_status: Some(AgenticBucketStatus {
                status: Some(status.clone()),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, status: {}",
                result.status(),
                common::request_id(result.headers()),
                status
            );
        }
        Err(e) => {
            common::print_error("PutAgenticBucketStatus", &e);
            std::process::exit(1);
        }
    }
}
