//! Demonstrates: Retrieve the ACL of an object.
//!
//! Run: cargo run --example get_object_acl -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::GetObjectAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .get_object_acl(&GetObjectAclRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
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
            common::print_error("GetObjectAcl", &e);
            std::process::exit(1);
        }
    }
}
