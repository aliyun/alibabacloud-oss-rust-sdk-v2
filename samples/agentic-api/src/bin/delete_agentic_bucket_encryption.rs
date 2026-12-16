//! Demonstrates: Delete the default server-side encryption method of an agentic bucket.
//!
//! Run: cargo run --bin delete_agentic_bucket_encryption -- --region <region> \
//!          --account-id <id> --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::DeleteAgenticBucketEncryptionRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .delete_agentic_bucket_encryption(&DeleteAgenticBucketEncryptionRequest {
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
            common::print_error("DeleteAgenticBucketEncryption", &e);
            std::process::exit(1);
        }
    }
}
