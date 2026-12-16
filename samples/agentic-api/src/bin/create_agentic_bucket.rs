//! Demonstrates: Create an agentic bucket.
//!
//! Run: cargo run --bin create_agentic_bucket -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--endpoint <endpoint>] \
//!          [--storage-class <Standard|IA|Archive>] [--redundancy-type <LRS|ZRS>]
//!
//! The name is written short: the client expands it to
//! `{bucket}-{account-id}-{region}-ab-apsr` and signs the expanded name.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::{
    CreateAgenticBucketConfiguration, CreateAgenticBucketRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--storage-class <Standard|IA|Archive>] [--redundancy-type <LRS|ZRS>]",
        );
    }
    let client = common::create_agentic_client(&args);

    match client
        .create_agentic_bucket(&CreateAgenticBucketRequest {
            bucket: Some(args.bucket),
            create_agentic_bucket_configuration: Some(CreateAgenticBucketConfiguration {
                storage_class: common::extra_arg("--storage-class"),
                data_redundancy_type: common::extra_arg("--redundancy-type"),
            }),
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
        }
        Err(e) => {
            common::print_error("CreateAgenticBucket", &e);
            std::process::exit(1);
        }
    }
}
