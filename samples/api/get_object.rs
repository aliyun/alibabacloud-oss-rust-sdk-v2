//! Demonstrates: Download an object and print its content.
//!
//! Run: cargo run --example get_object -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::client::BodyDataReader;
use alibabacloud_oss_sdk_rust_v2::models::GetObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .get_object(&GetObjectRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(mut result) => {
            println!(
                "status code: {}, requestId: {}, contentLength: {:?}, contentType: {:?}, etag: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.content_length(),
                result.content_type(),
                result.etag()
            );
            match result.get_all_data().await {
                Ok(data) => {
                    println!("content: {}", String::from_utf8_lossy(&data));
                }
                Err(e) => {
                    common::print_error("GetObject read body", &e);
                    std::process::exit(1);
                }
            }
        }
        Err(e) => {
            common::print_error("GetObject", &e);
            std::process::exit(1);
        }
    }
}
