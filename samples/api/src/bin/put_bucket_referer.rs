//! Demonstrates: Configure the hotlink protection (referer) of a bucket.
//!
//! Run: cargo run --bin put_bucket_referer -- --region <region> --bucket <bucket> \
//!          [--allow-empty <true|false>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    PutBucketRefererRequest, RefererConfiguration, RefererList,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--allow-empty <true|false>]");
    }
    let client = common::create_client(&args);
    let allow_empty = common::extra_arg("--allow-empty").unwrap_or_else(|| "true".to_string());

    match client
        .put_bucket_referer(&PutBucketRefererRequest {
            bucket: Some(args.bucket.clone()),
            referer_configuration: Some(RefererConfiguration {
                allow_empty_referer: Some(allow_empty == "true"),
                referer_list: Some(RefererList {
                    referers: vec![
                        "http://www.aliyun.com".to_string(),
                        "https://www.aliyun.com".to_string(),
                    ],
                }),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, allowEmptyReferer: {}",
                result.status(),
                common::request_id(result.headers()),
                allow_empty
            );
        }
        Err(e) => {
            common::print_error("PutBucketReferer", &e);
            std::process::exit(1);
        }
    }
}
