//! Demonstrates: Read the hotlink protection (referer) configuration of a bucket.
//!
//! Run: cargo run --bin get_bucket_referer -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketRefererRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_referer(&GetBucketRefererRequest {
            bucket: Some(args.bucket.clone()),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers()),
            );
            if let Some(config) = result.referer_configuration.as_ref() {
                println!(
                    "allowEmptyReferer: {:?}, allowTruncateQueryString: {:?}, truncatePath: {:?}",
                    config.allow_empty_referer,
                    config.allow_truncate_query_string,
                    config.truncate_path
                );
                if let Some(list) = config.referer_list.as_ref() {
                    for referer in &list.referers {
                        println!("referer: {referer}");
                    }
                }
                if let Some(black) = config.referer_blacklist.as_ref() {
                    for referer in &black.referers {
                        println!("blacklisted referer: {referer}");
                    }
                }
            }
        }
        Err(e) => {
            common::print_error("GetBucketReferer", &e);
            std::process::exit(1);
        }
    }
}
