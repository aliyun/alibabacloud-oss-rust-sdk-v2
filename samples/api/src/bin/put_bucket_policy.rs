//! Demonstrates: Attach a resource policy to a bucket.
//!
//! Run: cargo run --bin put_bucket_policy -- --region <region> --bucket <bucket> \
//!          [--policy <json>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::PutBucketPolicyRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--policy <json>]");
    }
    let client = common::create_client(&args);
    // A policy is a JSON document, so the sample builds one for the bucket it is given
    // rather than hard-coding a resource name.
    let document = common::extra_arg("--policy").unwrap_or_else(|| {
        format!(
            "{{\"Version\":\"1\",\"Statement\":[{{\"Effect\":\"Deny\",\"Principal\":[\"*\"],\
             \"Action\":[\"oss:GetObject\"],\"Resource\":[\"acs:oss:*:*:{}/*\"]}}]}}",
            args.bucket
        )
    });

    match client
        .put_bucket_policy(&PutBucketPolicyRequest {
            bucket: Some(args.bucket),
            body: Some(document.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, policy: {}",
                result.status(),
                common::request_id(result.headers()),
                document
            );
        }
        Err(e) => {
            common::print_error("PutBucketPolicy", &e);
            std::process::exit(1);
        }
    }
}
