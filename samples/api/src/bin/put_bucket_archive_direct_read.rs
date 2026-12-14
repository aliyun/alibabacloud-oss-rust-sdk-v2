//! Demonstrates: Turn real-time access of Archive objects on or off for a bucket.
//!
//! Run: cargo run --bin put_bucket_archive_direct_read -- --region <region> --bucket <bucket> \
//!          [--enabled <true|false>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    ArchiveDirectReadConfiguration, PutBucketArchiveDirectReadRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--enabled <true|false>]");
    }
    let client = common::create_client(&args);
    // The container carries one flag, and writing false is how the setting goes back: there is
    // no Delete counterpart. A value that is neither true nor false leaves the element out,
    // which the service refuses.
    let enabled = common::extra_arg("--enabled").unwrap_or_else(|| "true".to_string());

    match client
        .put_bucket_archive_direct_read(&PutBucketArchiveDirectReadRequest {
            bucket: Some(args.bucket),
            archive_direct_read_configuration: Some(ArchiveDirectReadConfiguration {
                enabled: enabled.parse::<bool>().ok(),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, enabled: {}",
                result.status(),
                common::request_id(result.headers()),
                enabled
            );
        }
        Err(e) => {
            common::print_error("PutBucketArchiveDirectRead", &e);
            std::process::exit(1);
        }
    }
}
