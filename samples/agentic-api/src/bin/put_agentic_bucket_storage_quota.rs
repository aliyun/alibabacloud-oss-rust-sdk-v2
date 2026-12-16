//! Demonstrates: Set the default storage quota the bucket spaces of an agentic bucket get.
//!
//! Run: cargo run --bin put_agentic_bucket_storage_quota -- --region <region> \
//!          --account-id <id> --bucket <bucket> [--quota <bytes>] [--mode <Strict|Warning>]
//!
//! `Strict` refuses a write that would take a space over the quota, while `Warning`
//! only reports the usage.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::{
    PutAgenticBucketStorageQuotaRequest, QuotaConfiguration,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--quota <bytes>] [--mode <Strict|Warning>]",
        );
    }
    let client = common::create_agentic_client(&args);
    let quota = common::extra_arg("--quota")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(10_737_418_240);
    let mode = common::extra_arg("--mode").unwrap_or_else(|| "Strict".to_string());

    match client
        .put_agentic_bucket_storage_quota(&PutAgenticBucketStorageQuotaRequest {
            bucket: Some(args.bucket),
            quota_configuration: Some(QuotaConfiguration {
                storage_quota: Some(quota),
                mode: Some(mode.clone()),
                // The usage is reported by the service, not written by the caller.
                current_usage: None,
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, quota: {quota} bytes, mode: {mode}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("PutAgenticBucketStorageQuota", &e);
            std::process::exit(1);
        }
    }
}
