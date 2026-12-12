//! Demonstrates: Seal an appendable object so that no further data can be
//! appended to it.
//!
//! Run: cargo run --bin seal_append_object -- --region <region> --bucket <bucket> --key <key> --position <length>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::SealAppendObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> --position <length>");
    }
    let client = common::create_client(&args);

    // `position` is the length the appendable object is expected to have, which is
    // the `nextPosition` the last AppendObject reported.
    let position = common::extra_arg("--position")
        .and_then(|value| value.parse::<i64>().ok())
        .unwrap_or(0);

    match client
        .seal_append_object(&SealAppendObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            position: Some(position),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, sealedTime: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.sealed_time()
            );
        }
        Err(e) => {
            common::print_error("SealAppendObject", &e);
            std::process::exit(1);
        }
    }
}
