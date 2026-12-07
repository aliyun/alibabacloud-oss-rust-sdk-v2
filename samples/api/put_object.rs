//! Demonstrates: Upload a string as an object.
//!
//! Run: cargo run --example put_object -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest;
use alibabacloud_oss_sdk_rust_v2::RequestBody;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    let data = "hello world";
    match client
        .put_object(&PutObjectRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            body: Some(RequestBody::from_string(data.to_string())),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, etag: {:?}, hashCrc64ecma: {:?}, versionId: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.etag(),
                result.hash_crc64(),
                result.version_id()
            );
        }
        Err(e) => {
            common::print_error("PutObject", &e);
            std::process::exit(1);
        }
    }
}
