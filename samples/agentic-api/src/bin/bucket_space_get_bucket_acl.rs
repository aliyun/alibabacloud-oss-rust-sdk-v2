//! Demonstrates: Retrieve the ACL of a bucket space.
//!
//! Run: cargo run --bin bucket_space_get_bucket_acl -- --region <region> --account-id <id> \
//!          --bucket <space-name>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name>");
    }
    let client = common::create_bucket_space_client(&args);

    match client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl: {}, owner: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.acl(),
                result
                    .access_control_policy
                    .as_ref()
                    .and_then(|p| p.owner.as_ref())
            );
        }
        Err(e) => {
            common::print_error("GetBucketAcl of a bucket space", &e);
            std::process::exit(1);
        }
    }
}
