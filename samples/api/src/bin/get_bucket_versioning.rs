//! Demonstrates: Read the versioning state of a bucket.
//!
//! Run: cargo run --bin get_bucket_versioning -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketVersioningRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_versioning(&GetBucketVersioningRequest {
            bucket: Some(args.bucket.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, versioning status: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.versioning_status()
            );
        }
        Err(e) => {
            common::print_error("GetBucketVersioning", &e);
            std::process::exit(1);
        }
    }
}
