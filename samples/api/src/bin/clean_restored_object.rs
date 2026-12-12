//! Demonstrates: Clean the restored copy of an Archive object before the
//! restore task expires.
//!
//! Run: cargo run --bin clean_restored_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::CleanRestoredObjectRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    match client
        .clean_restored_object(&CleanRestoredObjectRequest {
            bucket: Some(args.bucket),
            key: Some(args.key),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            // The object is no longer readable once the restored copy is gone, so
            // a successful request only carries the status and the request id.
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("CleanRestoredObject", &e);
            std::process::exit(1);
        }
    }
}
