//! Demonstrates: Read the tags of a bucket.
//!
//! Run: cargo run --bin get_bucket_tags -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketTagsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_tags(&GetBucketTagsRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // A bucket without tags answers an empty set, so the list may be blank.
            let tags: Vec<String> = result
                .tags()
                .iter()
                .map(|tag| {
                    format!(
                        "{}={}",
                        tag.key.as_deref().unwrap_or(""),
                        tag.value.as_deref().unwrap_or("")
                    )
                })
                .collect();
            println!(
                "status code: {}, requestId: {}, tags: {}",
                result.status(),
                common::request_id(result.headers()),
                tags.join(",")
            );
        }
        Err(e) => {
            common::print_error("GetBucketTags", &e);
            std::process::exit(1);
        }
    }
}
