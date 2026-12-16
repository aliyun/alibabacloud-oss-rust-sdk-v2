//! Demonstrates: Read the default server-side encryption method of an agentic bucket.
//!
//! Run: cargo run --bin get_agentic_bucket_encryption -- --region <region> --account-id <id> \
//!          --bucket <bucket>

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::GetAgenticBucketEncryptionRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    match client
        .get_agentic_bucket_encryption(&GetAgenticBucketEncryptionRequest {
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
                .and_then(|rule| rule.apply_server_side_encryption_by_default.as_ref());
            match by_default {
                Some(by_default) => println!(
                    "algorithm: {:?}, kmsKeyId: {:?}, kmsDataEncryption: {:?}",
                    by_default.sse_algorithm,
                    by_default.kms_master_key_id,
                    by_default.kms_data_encryption
                ),
                // A bucket whose rule was never written, or was deleted, answers with
                // 404.
                None => println!("encryption: unset"),
            }
        }
        Err(e) => {
            common::print_error("GetAgenticBucketEncryption", &e);
            std::process::exit(1);
        }
    }
}
