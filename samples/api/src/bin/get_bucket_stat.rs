//! Demonstrates: Read the storage usage and object counts of a bucket.
//!
//! Run: cargo run --bin get_bucket_stat -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketStatRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_stat(&GetBucketStatRequest {
            bucket: Some(args.bucket.clone()),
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
            if let Some(stat) = result.bucket_stat() {
                println!(
                    "storage: {:?}, objectCount: {:?}, lastModifiedTime: {:?}",
                    stat.storage, stat.object_count, stat.last_modified_time
                );
            }
        }
        Err(e) => {
            common::print_error("GetBucketStat", &e);
            std::process::exit(1);
        }
    }
}
