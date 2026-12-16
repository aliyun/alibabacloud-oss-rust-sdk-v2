//! Demonstrates: Read the access control list of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket_acl -- --region <region> --account-id <id> \
//!          --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket_acl(&GetAgenticBucketAclRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.acl()
            );
            if let Some(policy) = result.access_control_policy.as_ref() {
                println!(
                    "owner: {:?}, grant: {:?}",
                    policy.owner.as_ref().and_then(|owner| owner.id.as_ref()),
                    policy
                        .access_control_list
                        .as_ref()
                        .and_then(|list| list.grant.as_ref())
                );
            }
        }
        Err(e) => {
            common::print_error("GetAgenticBucketAcl", &e);
            std::process::exit(1);
        }
    }
}
