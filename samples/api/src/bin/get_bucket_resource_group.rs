//! Demonstrates: Query the resource group a bucket belongs to.
//!
//! Run: cargo run --bin get_bucket_resource_group -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketResourceGroupRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_resource_group(&GetBucketResourceGroupRequest {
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
            // The bucket belongs to a group whether or not anyone moved it, so the read
            // answers with the default group instead of failing.
            let id = result
                .bucket_resource_group_configuration
                .as_ref()
                .and_then(|configuration| configuration.resource_group_id.as_deref());
            println!("resource group: {:?}", id);
        }
        Err(e) => {
            common::print_error("GetBucketResourceGroup", &e);
            std::process::exit(1);
        }
    }
}
