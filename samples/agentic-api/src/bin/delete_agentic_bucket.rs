//! Demonstrates: Delete an agentic bucket.
//!
//! Run: cargo run --bin delete_agentic_bucket -- --region <region> --account-id <id> \
//!          --bucket <bucket>
//!
//! The bucket has to be disabled first. A delete that runs right after the status
//! write is refused with `AgenticBucketNotReady`.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::DeleteAgenticBucketRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .delete_agentic_bucket(&DeleteAgenticBucketRequest {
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
        }
        Err(e) => {
            common::print_error("DeleteAgenticBucket", &e);
            std::process::exit(1);
        }
    }
}
