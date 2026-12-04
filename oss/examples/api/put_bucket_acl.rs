//! Demonstrates: Set the ACL of a bucket.
//!
//! Run: cargo run --example put_bucket_acl -- --region <region> --bucket <bucket> \
//!          [--acl <private|public-read|public-read-write>]

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::PutBucketAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let acl = common::extra_arg("--acl").unwrap_or_else(|| "private".to_string());
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--acl <acl>]");
    }
    let client = common::create_client(&args);

    match client
        .put_bucket_acl(&PutBucketAclRequest {
            bucket: args.bucket.clone(),
            bucket_acl_type: acl.clone(),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl set to: {}",
                result.common.status,
                common::request_id(&result.common),
                acl
            );
        }
        Err(e) => {
            common::print_error("PutBucketAcl", &e);
            std::process::exit(1);
        }
    }
}
