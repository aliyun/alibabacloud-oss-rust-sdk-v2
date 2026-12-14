//! Demonstrates: Query whether a bucket records the last access time of its objects.
//!
//! Run: cargo run --bin get_bucket_access_monitor -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketAccessMonitorRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_access_monitor(&GetBucketAccessMonitorRequest {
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
            // Every bucket carries the state, so the read answers even for a bucket nobody
            // configured — with Disabled.
            let status = result
                .access_monitor_configuration
                .as_ref()
                .and_then(|configuration| configuration.status.as_deref());
            println!("tracking: {status:?}");
        }
        Err(e) => {
            common::print_error("GetBucketAccessMonitor", &e);
            std::process::exit(1);
        }
    }
}
