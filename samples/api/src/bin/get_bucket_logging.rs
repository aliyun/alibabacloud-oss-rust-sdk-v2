//! Demonstrates: Read the access log collection configuration of a bucket.
//!
//! Run: cargo run --bin get_bucket_logging -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketLoggingRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_logging(&GetBucketLoggingRequest {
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
            let enabled = result
                .bucket_logging_status
                .as_ref()
                .and_then(|status| status.logging_enabled.as_ref())
                // An empty container is how the service reports logging as switched off.
                .filter(|state| state.target_bucket.is_some());
            match enabled {
                Some(enabled) => println!(
                    "targetBucket: {:?}, targetPrefix: {:?}, loggingRole: {:?}",
                    enabled.target_bucket, enabled.target_prefix, enabled.logging_role
                ),
                // The element is absent while logging is switched off.
                None => println!("logging: disabled"),
            }
        }
        Err(e) => {
            common::print_error("GetBucketLogging", &e);
            std::process::exit(1);
        }
    }
}
