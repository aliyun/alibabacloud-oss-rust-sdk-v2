//! Demonstrates: Retrieve the ACL of a bucket.
//!
//! Run: cargo run --example get_bucket_acl -- --region <region> --bucket <bucket>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_acl(&GetBucketAclRequest {
            bucket: Some(args.bucket.clone()),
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
            common::print_error("GetBucketAcl", &e);
            std::process::exit(1);
        }
    }
}
