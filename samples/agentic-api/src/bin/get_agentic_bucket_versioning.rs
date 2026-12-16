//! Demonstrates: Read the versioning state of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket_versioning -- --region <region> --account-id <id> \
//!          --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketVersioningRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket_versioning(&GetAgenticBucketVersioningRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, versioning: {:?}",
                result.status(),
                common::request_id(result.headers()),
                // A bucket versioning was never set on answers without a status.
                result
                    .versioning_configuration
                    .as_ref()
                    .and_then(|configuration| configuration.status.as_ref())
            );
        }
        Err(e) => {
            common::print_error("GetAgenticBucketVersioning", &e);
            std::process::exit(1);
        }
    }
}
