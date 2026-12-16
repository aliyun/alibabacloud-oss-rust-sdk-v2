//! Demonstrates: Write a resource policy on an agentic bucket.
//!
//! Run: cargo run --bin put_agentic_bucket_policy -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--policy <json>]
//!
//! The document is the same JSON the bucket policy API takes, and it is sent as the
//! request body verbatim. Without `--policy` the sample allows anonymous reads on the
//! whole bucket.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::PutAgenticBucketPolicyRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket> [--policy <json>]");
    }
    let client = common::create_agentic_client(&args);
    // The default document is built from the account id the caller passed.
    let policy = common::extra_arg("--policy").unwrap_or_else(|| {
        format!(
            "{{\"Version\":\"1\",\"Statement\":[{{\"Effect\":\"Allow\",\"Action\":[\"oss:GetObject\"],\
             \"Principal\":[\"*\"],\"Resource\":[\"acs:oss:*:{}:*\"]}}]}}",
            args.account_id
        )
    });

    match client
        .put_agentic_bucket_policy(&PutAgenticBucketPolicyRequest {
            bucket: Some(args.bucket),
            body: Some(policy),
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
            common::print_error("PutAgenticBucketPolicy", &e);
            std::process::exit(1);
        }
    }
}
