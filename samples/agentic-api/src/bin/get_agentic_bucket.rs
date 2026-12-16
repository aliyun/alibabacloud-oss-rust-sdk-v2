//! Demonstrates: Read the description of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket -- --region <region> --account-id <id> \
//!          --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket(&GetAgenticBucketRequest {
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
            // A bucket that exists always answers with its description.
            if let Some(info) = result.agentic_bucket_info.as_ref() {
                println!(
                    "name: {:?}, owner: {:?}, region: {:?}, status: {:?}, storageClass: {:?}, \
                     dataRedundancyType: {:?}, createTime: {:?}, resourceType: {:?}",
                    info.name,
                    info.owner,
                    info.region,
                    info.status,
                    info.storage_class,
                    info.data_redundancy_type,
                    info.create_time,
                    info.bucket_resource_type
                );
                println!(
                    "acl: {:?}, versioning: {:?}, publicAccessBlock: {:?}",
                    info.acl, info.versioning, info.public_access_block
                );
            }
        }
        Err(e) => {
            common::print_error("GetAgenticBucket", &e);
            std::process::exit(1);
        }
    }
}
