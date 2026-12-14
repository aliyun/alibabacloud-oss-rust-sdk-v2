//! Demonstrates: Query whether the Archive objects of a bucket are read in real time.
//!
//! Run: cargo run --bin get_bucket_archive_direct_read -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketArchiveDirectReadRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_archive_direct_read(&GetBucketArchiveDirectReadRequest {
            bucket: Some(args.bucket),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
            // Unlike an unset logging or transfer acceleration configuration, the setting is
            // never missing: a bucket nobody configured answers false.
            let enabled = result
                .archive_direct_read_configuration
                .as_ref()
                .and_then(|configuration| configuration.enabled);
            println!("enabled: {enabled:?}");
        }
        Err(e) => {
            common::print_error("GetBucketArchiveDirectRead", &e);
            std::process::exit(1);
        }
    }
}
