//! Demonstrates: Create a bucket space under an agentic bucket.
//!
//! Run: cargo run --bin bucket_space_put_bucket -- --region <region> --account-id <id> \
//!          --bucket <space-name> --agentic-bucket <parent-short-name>
//!
//! The space is created through an ordinary `PutBucket`, addressed by its own short
//! name, with the parent named in full in the `x-oss-agentic-bucket` header. The space
//! client adds the `bs-apsr` suffix to every bucket it is given.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::PutBucketRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let parent = common::extra_arg("--agentic-bucket").unwrap_or_default();
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.account_id.is_empty()
        || parent.is_empty()
    {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <space-name> --agentic-bucket <parent-short-name>",
        );
    }
    let client = common::create_bucket_space_client(&args);

    // The header names the parent by its physical name.
    let parent_full = common::agentic_bucket_name(&args, &parent);

    match client
        .put_bucket(&PutBucketRequest {
            bucket: Some(args.bucket.clone()),
            agentic_bucket: Some(parent_full.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // The name the client addressed the space with.
            let space_full = common::create_bucket_space_helper(&args).to_bucket_name(&args.bucket);
            println!(
                "status code: {}, requestId: {}, space: {space_full}, parent: {parent_full}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("PutBucket of a bucket space", &e);
            std::process::exit(1);
        }
    }
}
