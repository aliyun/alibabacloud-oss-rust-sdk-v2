//! Demonstrates: Query the Block Public Access setting of a bucket.
//!
//! Run: cargo run --bin get_bucket_public_access_block -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketPublicAccessBlockRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_public_access_block(&GetBucketPublicAccessBlockRequest {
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
            // The read answers whether or not anybody configured the bucket, so a bucket nobody
            // wrote to carries the flag too rather than refusing the request.
            let blocked = result
                .public_access_block_configuration
                .as_ref()
                .and_then(|configuration| configuration.block_public_access);
            println!("block public access: {blocked:?}");
        }
        Err(e) => {
            common::print_error("GetBucketPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
