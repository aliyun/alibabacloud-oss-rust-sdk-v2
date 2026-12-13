//! Demonstrates: Process an object, e.g. resize an image, and save the result
//! under another key.
//!
//! Run: cargo run --bin process_object -- --region <region> --bucket <bucket> --key <key> --target-key <target-key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::ProcessObjectRequest;
use base64::Engine;
use base64::engine::general_purpose;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    let target_key = common::extra_arg("--target-key").unwrap_or_default();
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || target_key.is_empty()
    {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> --target-key <target-key>");
    }
    let client = common::create_client(&args);

    // A saveas is what makes the service answer with the object it wrote. Both the
    // bucket and the key are carried base64-encoded.
    let process = format!(
        "image/resize,w_100|sys/saveas,o_{},b_{}",
        general_purpose::STANDARD.encode(&target_key),
        general_purpose::STANDARD.encode(&args.bucket)
    );

    match client
        .process_object(&ProcessObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            process: Some(process),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, body: {}",
                result.status(),
                common::request_id(result.headers()),
                result.body()
            );
        }
        Err(e) => {
            common::print_error("ProcessObject", &e);
            std::process::exit(1);
        }
    }
}
