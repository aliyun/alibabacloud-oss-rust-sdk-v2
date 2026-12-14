//! Demonstrates: Configure the cross-origin rules of a bucket.
//!
//! Run: cargo run --bin put_bucket_cors -- --region <region> --bucket <bucket> \
//!          [--allowed-origin <origin>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{CORSConfiguration, CORSRule, PutBucketCorsRequest};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> [--allowed-origin <origin>]");
    }
    let client = common::create_client(&args);
    let origin = common::extra_arg("--allowed-origin")
        .unwrap_or_else(|| "http://www.aliyun.com".to_string());

    let rules = vec![
        CORSRule {
            allowed_origins: vec![origin.clone()],
            allowed_methods: vec!["GET".to_string(), "PUT".to_string()],
            allowed_headers: vec!["*".to_string()],
            expose_headers: vec!["ETag".to_string()],
            max_age_seconds: Some(100000),
        },
        CORSRule {
            allowed_origins: vec!["*".to_string()],
            allowed_methods: vec!["GET".to_string()],
            ..Default::default()
        },
    ];
    let rule_count = rules.len();

    match client
        .put_bucket_cors(&PutBucketCorsRequest {
            bucket: Some(args.bucket),
            cors_configuration: Some(CORSConfiguration {
                cors_rules: rules,
                response_vary: Some(false),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, rules: {}, origin: {}",
                result.status(),
                common::request_id(result.headers()),
                rule_count,
                origin
            );
        }
        Err(e) => {
            common::print_error("PutBucketCors", &e);
            std::process::exit(1);
        }
    }
}
