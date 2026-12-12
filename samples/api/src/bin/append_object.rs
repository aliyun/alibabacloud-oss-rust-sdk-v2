//! Demonstrates: Append data to an appendable object and check the CRC64 of the
//! whole object.
//!
//! Run: cargo run --bin append_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::models::AppendObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // The first append of an object writes at position 0. Starting the CRC64 from
    // 0 makes the client compare the CRC64 of the object it built with the one
    // the service reports, and the response states where the next append goes.
    let first = match client
        .append_object(&AppendObjectRequest {
            bucket: Some(args.bucket.clone()),
            key: Some(args.key.clone()),
            position: Some(0),
            body: Some(RequestBody::from_string("hello ".to_string())),
            init_hash_crc64: Some(0),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, nextPosition: {}, hashCrc64ecma: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.next_position(),
                result.hash_crc64()
            );
            result
        }
        Err(e) => {
            common::print_error("AppendObject", &e);
            std::process::exit(1);
        }
    };

    // A following append continues from both reported values: the position the
    // object has grown to, and the CRC64 of the content already on the server.
    let request = AppendObjectRequest {
        bucket: Some(args.bucket),
        key: Some(args.key),
        position: Some(first.next_position()),
        body: Some(RequestBody::from_string("world".to_string())),
        init_hash_crc64: Some(first.hash_crc64_as_u64()),
        ..Default::default()
    };

    match client.append_object(&request).await {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, nextPosition: {}, hashCrc64ecma: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.next_position(),
                result.hash_crc64()
            );
        }
        Err(e) => {
            common::print_error("AppendObject", &e);
            std::process::exit(1);
        }
    }
}
