//! Demonstrates: Read an object back from a bucket space.
//!
//! Run: cargo run --bin bucket_space_get_object -- --region <region> --account-id <id> \
//!          --bucket <space-name> --key <key>
//!
//! The space client expands the short name; a plain client would need the full
//! `{space-name}-{account-id}-{region}-bs-apsr` name.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::BodyDataReader;
use alibabacloud_oss_sdk_rust_v2::models::GetObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty()
        || args.bucket.is_empty()
        || args.key.is_empty()
        || args.account_id.is_empty()
    {
        common::print_usage_and_exit(" --account-id <id> --bucket <space-name> --key <key>");
    }
    let client = common::create_bucket_space_client(&args);

    match client
        .get_object(&GetObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            ..Default::default()
        })
        .await
    {
        Ok(mut result) => match result.get_all_data().await {
            Ok(data) => println!(
                "status code: {}, requestId: {}, content type: {}, content: {}",
                result.status(),
                common::request_id(result.headers()),
                result.content_type(),
                String::from_utf8_lossy(&data)
            ),
            Err(e) => {
                common::print_error("GetObject read body", &e);
                std::process::exit(1);
            }
        },
        Err(e) => {
            common::print_error("GetObject on a bucket space", &e);
            std::process::exit(1);
        }
    }
}
