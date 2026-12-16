//! Demonstrates: Set the ACL of a bucket space.
//!
//! Run: cargo run --bin bucket_space_put_bucket_acl -- --region <region> --account-id <id> \
//!          --bucket <space-name> [--acl <private|public-read|public-read-write>]
//!
//! Some accounts refuse a public ACL.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::PutBucketAclRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name> [--acl <acl>]");
    }
    let client = common::create_bucket_space_client(&args);
    let acl = common::extra_arg("--acl").unwrap_or_else(|| "private".to_string());

    match client
        .put_bucket_acl(&PutBucketAclRequest {
            bucket: Some(args.bucket),
            acl: Some(acl.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, acl: {acl}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("PutBucketAcl of a bucket space", &e);
            std::process::exit(1);
        }
    }
}
