//! Demonstrates: Enable or suspend versioning on a bucket.
//!
//! Run: cargo run --bin put_bucket_versioning -- --region <region> --bucket <bucket> \
//!          [--status <Enabled|Suspended>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{PutBucketVersioningRequest, VersioningConfiguration};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let status = common::extra_arg("--status").unwrap_or_else(|| "Enabled".to_string());
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--status <Enabled|Suspended>]");
    }
    let client = common::create_client(&args);

    match client
        .put_bucket_versioning(&PutBucketVersioningRequest {
            bucket: Some(args.bucket.clone()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some(status.clone()),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, versioning set to: {}",
                result.status(),
                common::request_id(result.headers()),
                status
            );
        }
        Err(e) => {
            common::print_error("PutBucketVersioning", &e);
            std::process::exit(1);
        }
    }
}
