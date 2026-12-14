//! Demonstrates: Configure whether a bucket records the last access time of its objects.
//!
//! Run: cargo run --bin put_bucket_access_monitor -- --region <region> --bucket <bucket> \
//!          [--status <Enabled|Disabled>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    AccessMonitorConfiguration, PutBucketAccessMonitorRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--status <Enabled|Disabled>]");
    }
    let client = common::create_client(&args);
    // The service validates the value, and it is case-sensitive, so anything outside the two
    // documented spellings — a container that leaves the element out included — comes back as
    // MalformedXML. Writing Disabled is how tracking goes back: there is no Delete counterpart.
    let status = common::extra_arg("--status").unwrap_or_else(|| "Enabled".to_string());

    match client
        .put_bucket_access_monitor(&PutBucketAccessMonitorRequest {
            bucket: Some(args.bucket),
            access_monitor_configuration: Some(AccessMonitorConfiguration {
                status: Some(status.clone()),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, tracking: {}",
                result.status(),
                common::request_id(result.headers()),
                status
            );
        }
        Err(e) => {
            common::print_error("PutBucketAccessMonitor", &e);
            std::process::exit(1);
        }
    }
}
