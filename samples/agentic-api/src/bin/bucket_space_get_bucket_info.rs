//! Demonstrates: Retrieve the information of a bucket space.
//!
//! Run: cargo run --bin bucket_space_get_bucket_info -- --region <region> --account-id <id> \
//!          --bucket <space-name>
//!
//! A bucket space is an ordinary storage bucket underneath: the bucket APIs read it the
//! same way, and only the name it is addressed by differs.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketInfoRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name>");
    }
    let client = common::create_bucket_space_client(&args);

    match client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(args.bucket),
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
            common::print_error("GetBucketInfo of a bucket space", &e);
            std::process::exit(1);
        }
    }
}
