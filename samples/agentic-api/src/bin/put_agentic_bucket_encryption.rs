//! Demonstrates: Set the default server-side encryption method of an agentic bucket.
//!
//! Run: cargo run --bin put_agentic_bucket_encryption -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--algorithm <AES256|KMS|SM4>] [--kms-key-id <key-id>] \
//!          [--kms-data-encryption <SM4>]
//!
//! The rule is the same document the bucket encryption API takes; only the address
//! and the `encryption` subresource differ.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::PutAgenticBucketEncryptionRequest;
use alibabacloud_oss_sdk_rust_v2::models::{
    ApplyServerSideEncryptionByDefault, ServerSideEncryptionRule,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--algorithm <AES256|KMS|SM4>] [--kms-key-id <key-id>] [--kms-data-encryption <SM4>]",
        );
    }
    let client = common::create_agentic_client(&args);
    let algorithm = common::extra_arg("--algorithm").unwrap_or_else(|| "AES256".to_string());
    let kms_key_id = common::extra_arg("--kms-key-id");
    let kms_data_encryption = common::extra_arg("--kms-data-encryption");

    match client
        .put_agentic_bucket_encryption(&PutAgenticBucketEncryptionRequest {
            bucket: Some(args.bucket),
            server_side_encryption_rule: Some(ServerSideEncryptionRule {
                apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                    sse_algorithm: Some(algorithm.clone()),
                    kms_master_key_id: kms_key_id.clone(),
                    kms_data_encryption: kms_data_encryption.clone(),
                }),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, algorithm: {}",
                result.status(),
                common::request_id(result.headers()),
                algorithm
            );
        }
        Err(e) => {
            common::print_error("PutAgenticBucketEncryption", &e);
            std::process::exit(1);
        }
    }
}
