//! Demonstrates: Enable access log collection for a bucket.
//!
//! Run: cargo run --bin put_bucket_logging -- --region <region> --bucket <bucket> \
//!          [--target-bucket <bucket>] [--target-prefix <prefix>] [--logging-role <role>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    BucketLoggingStatus, LoggingEnabled, PutBucketLoggingRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(
            " --bucket <bucket> [--target-bucket <bucket>] [--target-prefix <prefix>] [--logging-role <role>]",
        );
    }
    let client = common::create_client(&args);
    let target_bucket = common::extra_arg("--target-bucket").unwrap_or_else(|| args.bucket.clone());
    let target_prefix = common::extra_arg("--target-prefix").unwrap_or_else(|| "log-".to_string());
    // The role is only sent when asked for: it has to exist in the account.
    let logging_role = common::extra_arg("--logging-role");

    match client
        .put_bucket_logging(&PutBucketLoggingRequest {
            bucket: Some(args.bucket),
            bucket_logging_status: Some(BucketLoggingStatus {
                logging_enabled: Some(LoggingEnabled {
                    target_bucket: Some(target_bucket.clone()),
                    target_prefix: Some(target_prefix.clone()),
                    logging_role: logging_role.clone(),
                }),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, targetBucket: {}, targetPrefix: {}, loggingRole: {:?}",
                result.status(),
                common::request_id(result.headers()),
                target_bucket,
                target_prefix,
                logging_role
            );
        }
        Err(e) => {
            common::print_error("PutBucketLogging", &e);
            std::process::exit(1);
        }
    }
}
