//! Demonstrates: Set the access control list of an agentic bucket.
//!
//! Run: cargo run --bin put_agentic_bucket_acl -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--acl <private|public-read|public-read-write>]
//!
//! The ACL travels as the `x-oss-acl` header; the request carries no body.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::PutAgenticBucketAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--acl <private|public-read|public-read-write>]",
        );
    }
    let client = common::create_agentic_client(&args);
    let acl = common::extra_arg("--acl").unwrap_or_else(|| "private".to_string());

    match client
        .put_agentic_bucket_acl(&PutAgenticBucketAclRequest {
            bucket: Some(args.bucket),
            acl: Some(acl.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl: {}",
                result.status(),
                common::request_id(result.headers()),
                acl
            );
        }
        Err(e) => {
            common::print_error("PutAgenticBucketAcl", &e);
            std::process::exit(1);
        }
    }
}
