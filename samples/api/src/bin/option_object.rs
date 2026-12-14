//! Demonstrates: Ask a bucket's CORS rules whether a cross-origin request is allowed.
//!
//! Run: cargo run --bin option_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::OptionObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // The preflight carries the cross-origin request it asks about, and nothing else: no body, no
    // subresource. The rules of the bucket answer.
    match client
        .option_object(&OptionObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            origin: Some("http://www.aliyun.com".to_string()),
            access_control_request_method: Some("PUT".to_string()),
            access_control_request_headers: Some("x-oss-test1,x-oss-test2".to_string()),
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
            // A header the rules do not grant is left out rather than answered empty.
            println!("allowOrigin: {:?}", result.access_control_allow_origin());
            println!("allowMethods: {:?}", result.access_control_allow_methods());
            println!("allowHeaders: {:?}", result.access_control_allow_headers());
            println!(
                "exposeHeaders: {:?}",
                result.access_control_expose_headers()
            );
            println!("maxAgeSeconds: {:?}", result.access_control_max_age());
        }
        Err(e) => {
            common::print_error("OptionObject", &e);
            std::process::exit(1);
        }
    }
}
