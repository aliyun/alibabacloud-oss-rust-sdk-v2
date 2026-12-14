//! Demonstrates: Move a bucket into another resource group.
//!
//! Run: cargo run --bin put_bucket_resource_group -- --region <region> --bucket <bucket> \
//!          [--id <resource-group-id>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    BucketResourceGroupConfiguration, PutBucketResourceGroupRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--id <resource-group-id>]");
    }
    let client = common::create_client(&args);
    // The default of an empty --id is the empty id, which the service takes as a move back
    // to the default resource group. Run get_bucket_resource_group first to read the id of
    // a group the account can actually use: any other value fails the precheck.
    let id = common::extra_arg("--id").unwrap_or_default();

    match client
        .put_bucket_resource_group(&PutBucketResourceGroupRequest {
            bucket: Some(args.bucket),
            bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
                resource_group_id: Some(id.clone()),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, resource group: {}",
                result.status(),
                common::request_id(result.headers()),
                if id.is_empty() {
                    "<default>"
                } else {
                    &id
                }
            );
        }
        Err(e) => {
            common::print_error("PutBucketResourceGroup", &e);
            std::process::exit(1);
        }
    }
}
