//! Demonstrates: Retrieve basic object metadata (size, ETag, last modified).
//!
//! Run: cargo run --example get_object_meta -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::GetObjectMetaRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .get_object_meta(&GetObjectMetaRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, contentLength: {:?}, etag: {:?}, lastModified: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.content_length(),
                result.etag(),
                result.last_modified()
            );
        }
        Err(e) => {
            common::print_error("GetObjectMeta", &e);
            std::process::exit(1);
        }
    }
}
