//! Demonstrates: Read the resource policy of a bucket.
//!
//! Run: cargo run --bin get_bucket_policy -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketPolicyRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_policy(&GetBucketPolicyRequest {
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
            // The document is handed back verbatim, so parsing it is left to the caller.
            match result.body.as_deref() {
                Some(body) => println!("policy: {body}"),
                None => println!("policy: unset"),
            }
        }
        Err(e) => {
            // A bucket that carries no policy answers 404 with the NoSuchBucketPolicy
            // code rather than an empty body.
            common::print_error("GetBucketPolicy", &e);
            std::process::exit(1);
        }
    }
}
