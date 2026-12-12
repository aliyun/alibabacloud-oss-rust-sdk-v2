//! Demonstrates: Delete the tag set of an object.
//!
//! Run: cargo run --bin delete_object_tagging -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectTaggingRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .delete_object_tagging(&DeleteObjectTaggingRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // Deleting the tags of an untagged object is not an error.
            println!(
                "status code: {}, requestId: {}, versionId: {}",
                result.status(),
                common::request_id(result.headers()),
                result.version_id()
            );
        }
        Err(e) => {
            common::print_error("DeleteObjectTagging", &e);
            std::process::exit(1);
        }
    }
}
