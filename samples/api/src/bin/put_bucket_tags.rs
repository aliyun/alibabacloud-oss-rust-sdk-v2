//! Demonstrates: Add tags to a bucket, replacing the tags it already has.
//!
//! Run: cargo run --bin put_bucket_tags -- --region <region> --bucket <bucket> \
//!          [--tags k1=v1,k2=v2]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{PutBucketTagsRequest, Tag, TagSet, Tagging};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let tags = common::extra_arg("--tags").unwrap_or_else(|| "env=prod".to_string());
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--tags k1=v1,k2=v2]");
    }
    let client = common::create_client(&args);

    // A pair without '=' carries an empty value, which the service stores as empty. A
    // list that ends up empty writes a tag set the service refuses, so removing the tags
    // of a bucket is what the DeleteBucketTags sample does.
    let tagging = Tagging {
        tag_set: Some(TagSet {
            tags: tags
                .split(',')
                .filter(|pair| !pair.is_empty())
                .map(|pair| {
                    let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
                    Tag {
                        key: Some(key.to_string()),
                        value: Some(value.to_string()),
                    }
                })
                .collect(),
        }),
    };

    match client
        .put_bucket_tags(&PutBucketTagsRequest {
            bucket: Some(args.bucket),
            tagging: Some(tagging),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, tags set to: {}",
                result.status(),
                common::request_id(result.headers()),
                tags
            );
        }
        Err(e) => {
            common::print_error("PutBucketTags", &e);
            std::process::exit(1);
        }
    }
}
