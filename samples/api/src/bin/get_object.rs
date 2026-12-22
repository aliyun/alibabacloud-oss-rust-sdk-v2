//! Demonstrates: Download an object and print its content.
//!
//! Run: cargo run --bin get_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_v2::models::GetObjectRequest;
use futures_util::TryStreamExt;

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
            // The body is a stream; every chunk is taken from the stream the result keeps.
            let mut data: Vec<u8> = Vec::new();
            while let Some(body) = result.body_mut() {
                match body.try_next().await {
                    Ok(Some(chunk)) => data.extend_from_slice(&chunk),
                    Ok(None) => break,
                    Err(e) => {
                        common::print_error("GetObject read body", &e);
                        std::process::exit(1);
                    }
                }
            }
            println!("content: {}", String::from_utf8_lossy(&data));
        }
        Err(e) => {
            common::print_error("GetObject", &e);
            std::process::exit(1);
        }
    }
}
