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
            bucket: args.bucket.clone(),
            key: args.key.clone(),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl: {:?}, owner: {:?}",
                result.common.status,
                common::request_id(&result.common),
                result.acl,
                result.owner
            );
        }
        Err(e) => {
            common::print_error("GetObjectAcl", &e);
            std::process::exit(1);
        }
    }
}
