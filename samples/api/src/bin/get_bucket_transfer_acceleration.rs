//! Demonstrates: Query whether a bucket is served through the acceleration endpoint.
//!
//! Run: cargo run --bin get_bucket_transfer_acceleration -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketTransferAccelerationRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_transfer_acceleration(&GetBucketTransferAccelerationRequest {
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
            // A bucket that never carried the container is not readable at all: the read
            // answers with NoSuchTransferAccelerationConfiguration, so reaching here means
            // somebody has written the setting.
            let enabled = result
                .transfer_acceleration_configuration
                .as_ref()
                .and_then(|configuration| configuration.enabled);
            println!("enabled: {enabled:?}");
        }
        Err(e) => {
            common::print_error("GetBucketTransferAcceleration", &e);
            std::process::exit(1);
        }
    }
}
