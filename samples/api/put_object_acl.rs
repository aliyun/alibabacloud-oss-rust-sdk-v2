//! Demonstrates: Set the ACL of an object.
//!
//! Run: cargo run --example put_object_acl -- --region <region> --bucket <bucket> --key <key> \
//!          [--acl <private|public-read|public-read-write>]

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::PutObjectAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let acl = common::extra_arg("--acl").unwrap_or_else(|| "private".to_string());
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> [--acl <acl>]");
    }
    let client = common::create_client(&args);

    match client
        .put_object_acl(&PutObjectAclRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            object_acl: Some(acl.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl set to: {}",
                result.status(),
                common::request_id(result.headers()),
                acl
            );
        }
        Err(e) => {
            common::print_error("PutObjectAcl", &e);
            std::process::exit(1);
        }
    }
}
