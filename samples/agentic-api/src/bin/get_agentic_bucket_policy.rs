//! Demonstrates: Read the resource policy of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket_policy -- --region <region> --account-id <id> \
//!          --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketPolicyRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket_policy(&GetAgenticBucketPolicyRequest {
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
            match result.body.as_deref() {
                Some(body) => println!("policy: {body}"),
                None => println!("policy: unset"),
            }
        }
        Err(e) => {
            common::print_error("GetAgenticBucketPolicy", &e);
            std::process::exit(1);
        }
    }
}
