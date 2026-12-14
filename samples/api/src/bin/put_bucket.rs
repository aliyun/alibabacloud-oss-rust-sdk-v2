//! Demonstrates: Create a bucket (PutBucket), optionally in a given resource group.
//!
//! Run: cargo run --bin put_bucket -- --region <region> --bucket <bucket> \
//!          [--resource-group-id <id>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{CreateBucketConfiguration, PutBucketRequest};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--resource-group-id <id>]");
    }
    let client = common::create_client(&args);
    // Without the id the bucket joins the default resource group of the account. The service
    // prechecks the value, so an id it cannot use is refused with ResourceGroupIdPreCheckError
    // and an empty one with InvalidArgument. Run get_bucket_resource_group to read an id the
    // account can use.
    let resource_group_id = common::extra_arg("--resource-group-id");

    match client
        .put_bucket(&PutBucketRequest {
            bucket: Some(args.bucket.clone()),
            create_bucket_configuration: Some(CreateBucketConfiguration {
                storage_class: Some("Standard".to_string()),
                ..Default::default()
            }),
            resource_group_id: resource_group_id.clone(),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket created: {}, resource group: {}",
                result.status(),
                common::request_id(result.headers()),
                args.bucket,
                resource_group_id.as_deref().unwrap_or("<default>")
            );
        }
        Err(e) => {
            common::print_error("PutBucket", &e);
            std::process::exit(1);
        }
    }
}
