//! Demonstrates: Read the cross-origin rules of a bucket.
//!
//! Run: cargo run --bin get_bucket_cors -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketCorsRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_cors(&GetBucketCorsRequest {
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
            if let Some(config) = result.cors_configuration.as_ref() {
                println!(
                    "responseVary: {:?}, rules: {}",
                    config.response_vary,
                    config.cors_rules.len()
                );
                for rule in &config.cors_rules {
                    println!("origin: {:?}", rule.allowed_origins);
                    println!("method: {:?}", rule.allowed_methods);
                    println!("header: {:?}", rule.allowed_headers);
                    println!("expose: {:?}", rule.expose_headers);
                    println!("maxAgeSeconds: {:?}", rule.max_age_seconds);
                }
            }
        }
        Err(e) => {
            common::print_error("GetBucketCors", &e);
            std::process::exit(1);
        }
    }
}
