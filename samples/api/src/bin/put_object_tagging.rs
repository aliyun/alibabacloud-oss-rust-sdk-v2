//! Demonstrates: Replace the tag set of an object.
//!
//! Run: cargo run --bin put_object_tagging -- --region <region> --bucket <bucket> --key <key> \
//!          [--tags k1=v1,k2=v2]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{PutObjectTaggingRequest, Tag, TagSet, Tagging};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let tags = common::extra_arg("--tags").unwrap_or_else(|| "k1=v1".to_string());
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> [--tags k1=v1,k2=v2]");
    }
    let client = common::create_client(&args);

    // A pair without '=' carries an empty value, which the service stores as empty.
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
        .put_object_tagging(&PutObjectTaggingRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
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
            common::print_error("PutObjectTagging", &e);
            std::process::exit(1);
        }
    }
}
