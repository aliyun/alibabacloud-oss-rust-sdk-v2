//! Demonstrates: Delete the Block Public Access setting of a bucket.
//!
//! Run: cargo run --bin delete_bucket_public_access_block -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketPublicAccessBlockRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .delete_bucket_public_access_block(&DeleteBucketPublicAccessBlockRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // The delete is answered without a body, and the read reports false afterwards.
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("DeleteBucketPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
