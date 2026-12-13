//! Demonstrates: Submit a processing task that runs in the background, e.g.
//! transcoding a video, and saves the result under another key.
//!
//! Run: cargo run --bin async_process_object -- --region <region> --bucket <bucket> --key <key> --target-key <target-key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::AsyncProcessObjectRequest;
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

    let process = format!(
        "video/convert,f_mp4|sys/saveas,o_{},b_{}",
        general_purpose::STANDARD.encode(&target_key),
        general_purpose::STANDARD.encode(&args.bucket)
    );

    match client
        .async_process_object(&AsyncProcessObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            process: Some(process),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // The body names the task, which is what the result is polled with.
            println!(
                "status code: {}, requestId: {}, body: {}",
                result.status(),
                common::request_id(result.headers()),
                result.body()
            );
        }
        Err(e) => {
            common::print_error("AsyncProcessObject", &e);
            std::process::exit(1);
        }
    }
}
