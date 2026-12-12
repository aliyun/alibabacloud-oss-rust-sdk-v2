//! Demonstrates: Read the tag set of an object.
//!
//! Run: cargo run --bin get_object_tagging -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetObjectTaggingRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .get_object_tagging(&GetObjectTaggingRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // An object without tags answers an empty set, so the list may be blank.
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
            common::print_error("GetObjectTagging", &e);
            std::process::exit(1);
        }
    }
}
