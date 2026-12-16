//! Demonstrates: Read the default storage quota of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket_storage_quota -- --region <region> \
//!          --account-id <id> --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketStorageQuotaRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket_storage_quota(&GetAgenticBucketStorageQuotaRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
            match result.quota_configuration.as_ref() {
                Some(quota) => println!(
                    "storageQuota: {:?}, mode: {:?}, currentUsage: {:?}",
                    quota.storage_quota, quota.mode, quota.current_usage
                ),
                None => println!("quota: unset"),
            }
        }
        Err(e) => {
            common::print_error("GetAgenticBucketStorageQuota", &e);
            std::process::exit(1);
        }
    }
}
