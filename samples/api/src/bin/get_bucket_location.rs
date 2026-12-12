//! Demonstrates: Read the region a bucket is located in.
//!
//! Run: cargo run --bin get_bucket_location -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketLocationRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_location(&GetBucketLocationRequest {
            bucket: Some(args.bucket.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, location: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.location_constraint()
            );
        }
        Err(e) => {
            common::print_error("GetBucketLocation", &e);
            std::process::exit(1);
        }
    }
}
