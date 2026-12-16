//! Demonstrates: Upload an object into a bucket space.
//!
//! Run: cargo run --bin bucket_space_put_object -- --region <region> --account-id <id> \
//!          --bucket <space-name> --key <key>
//!
//! The bucket space client is an ordinary client with the space naming built in: every
//! object API works on a space as it does on a storage bucket.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::RequestBody;
use alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest;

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
        .put_object(&PutObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            body: Some(RequestBody::from_string("hello world".to_string())),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, etag: {:?}",
                result.status(),
                common::request_id(result.headers()),
                result.etag()
            );
        }
        Err(e) => {
            common::print_error("PutObject on a bucket space", &e);
            std::process::exit(1);
        }
    }
}
