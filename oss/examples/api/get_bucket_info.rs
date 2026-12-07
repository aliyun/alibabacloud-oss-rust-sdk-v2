//! Demonstrates: Retrieve bucket information (location, storage class, ACL...).
//!
//! Run: cargo run --example get_bucket_info -- --region <region> --bucket <bucket>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketInfoRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_info(&GetBucketInfoRequest {
            bucket: Some(args.bucket.clone()),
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
            common::print_error("GetBucketInfo", &e);
            std::process::exit(1);
        }
    }
}
