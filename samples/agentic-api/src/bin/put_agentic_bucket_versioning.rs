//! Demonstrates: Set the versioning state of an agentic bucket.
//!
//! Run: cargo run --bin put_agentic_bucket_versioning -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--status <Enabled|Suspended>]
//!
//! The group has no delete: the state is written twice, `Enabled` or `Suspended`.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::PutAgenticBucketVersioningRequest;
use alibabacloud_oss_sdk_rust_v2::models::VersioningConfiguration;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--status <Enabled|Suspended>]",
        );
    }
    let client = common::create_agentic_client(&args);
    let status = common::extra_arg("--status").unwrap_or_else(|| "Enabled".to_string());

    match client
        .put_agentic_bucket_versioning(&PutAgenticBucketVersioningRequest {
            bucket: Some(args.bucket),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some(status.clone()),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, versioning: {}",
                result.status(),
                common::request_id(result.headers()),
                status
            );
        }
        Err(e) => {
            common::print_error("PutAgenticBucketVersioning", &e);
            std::process::exit(1);
        }
    }
}
