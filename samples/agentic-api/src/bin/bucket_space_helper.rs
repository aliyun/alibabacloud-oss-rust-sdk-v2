//! Demonstrates: Reach a bucket space from a plain client, addressed by the name a
//! BucketSpaceHelper builds.
//!
//! Run: cargo run --bin bucket_space_helper -- --region <region> --account-id <id> \
//!          --bucket <space-name>
//!
//! A plain client expands nothing: `to_bucket_name` turns the short space name into
//! `{space}-{account-id}-{region}-bs-apsr`, and that name is what the request carries.
//! `new_bucket_space_client()` is the form that keeps the expansion inside the client.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketInfoRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name>");
    }
    let space = common::create_bucket_space_helper(&args).to_bucket_name(&args.bucket);
    println!("resolved space name: {space}");
    let client = common::create_plain_client(&args);

    match client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(space),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
            if let Some(info) = result.bucket_info.as_ref() {
                println!(
                    "name: {:?}, location: {:?}, storageClass: {:?}, acl: {:?}, versioning: {:?}",
                    info.name,
                    info.location,
                    info.storage_class,
                    info.access_control_list,
                    info.versioning
                );
            }
        }
        Err(e) => {
            common::print_error("GetBucketInfo of a space through a plain client", &e);
            std::process::exit(1);
        }
    }
}
