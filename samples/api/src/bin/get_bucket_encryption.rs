//! Demonstrates: Read the default server-side encryption method of a bucket.
//!
//! Run: cargo run --bin get_bucket_encryption -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetBucketEncryptionRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .get_bucket_encryption(&GetBucketEncryptionRequest {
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
            let by_default = result
                .server_side_encryption_rule
                .as_ref()
                .and_then(|rule| rule.apply_server_side_encryption_by_default.as_ref())
                // A bucket without a rule fails the read with 404 instead of answering
                // with an empty container.
                .filter(|by_default| by_default.sse_algorithm.is_some());
            match by_default {
                Some(by_default) => println!(
                    "algorithm: {:?}, kmsKeyId: {:?}, kmsDataEncryption: {:?}",
                    by_default.sse_algorithm,
                    by_default.kms_master_key_id,
                    by_default.kms_data_encryption
                ),
                None => println!("encryption: unset"),
            }
        }
        Err(e) => {
            common::print_error("GetBucketEncryption", &e);
            std::process::exit(1);
        }
    }
}
