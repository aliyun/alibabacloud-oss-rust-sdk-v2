//! Demonstrates: Delete the tags of a bucket, or only the keys the subresource names.
//!
//! Run: cargo run --bin delete_bucket_tags -- --region <region> --bucket <bucket> \
//!          [--keys k1,k2]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketTagsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let keys = common::extra_arg("--keys");
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--keys k1,k2]");
    }
    let client = common::create_client(&args);

    let mut request = DeleteBucketTagsRequest {
        bucket: Some(args.bucket),
        ..Default::default()
    };
    // The subresource doubles as the list of keys to remove, so a request that carries
    // one leaves the tags outside it in place.
    if let Some(keys) = &keys {
        request.set_parameter("tagging", keys);
    }

    match client.delete_bucket_tags(&request).await {
        Ok(result) => {
            // Deleting the tags of an untagged bucket is not an error.
            println!(
                "status code: {}, requestId: {}, removed: {}",
                result.status(),
                common::request_id(result.headers()),
                keys.as_deref().unwrap_or("every tag")
            );
        }
        Err(e) => {
            common::print_error("DeleteBucketTags", &e);
            std::process::exit(1);
        }
    }
}
