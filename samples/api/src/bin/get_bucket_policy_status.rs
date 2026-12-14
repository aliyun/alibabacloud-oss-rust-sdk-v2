//! Demonstrates: Query whether the resource policy of a bucket allows public access.
//!
//! Run: cargo run --bin get_bucket_policy_status -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketPolicyStatusRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_policy_status(&GetBucketPolicyStatusRequest {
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
            // The verdict is derived from the policy the bucket carries, so a bucket
            // without one reads back as not public rather than failing the read.
            let is_public = result
                .policy_status
                .as_ref()
                .and_then(|status| status.is_public);
            println!("isPublic: {:?}", is_public);
        }
        Err(e) => {
            common::print_error("GetBucketPolicyStatus", &e);
            std::process::exit(1);
        }
    }
}
