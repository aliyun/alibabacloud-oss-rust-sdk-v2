//! Demonstrates: Retrieve object metadata without downloading the content.
//!
//! Run: cargo run --example head_object -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::HeadObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .head_object(&HeadObjectRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, contentLength: {:?}, contentType: {:?}, etag: {:?}, lastModified: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.content_length(),
                result.content_type(),
                result.etag(),
                result.last_modified()
            );
        }
        Err(e) => {
            common::print_error("HeadObject", &e);
            std::process::exit(1);
        }
    }
}
