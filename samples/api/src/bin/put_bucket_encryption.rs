//! Demonstrates: Set the default server-side encryption method of a bucket.
//!
//! Run: cargo run --bin put_bucket_encryption -- --region <region> --bucket <bucket> \
//!          [--algorithm <AES256|KMS|SM4>] [--kms-key-id <key-id>] \
//!          [--kms-data-encryption <SM4>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    ApplyServerSideEncryptionByDefault, PutBucketEncryptionRequest, ServerSideEncryptionRule,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(
            " --bucket <bucket> [--algorithm <AES256|KMS|SM4>] [--kms-key-id <key-id>] [--kms-data-encryption <SM4>]",
        );
    }
    let client = common::create_client(&args);
    let algorithm = common::extra_arg("--algorithm").unwrap_or_else(|| "AES256".to_string());
    // Both KMS fields are only sent when asked for: a key id has to exist in the
    // account, and KMS works with its default key when the id stays unset.
    let kms_key_id = common::extra_arg("--kms-key-id");
    let kms_data_encryption = common::extra_arg("--kms-data-encryption");

    match client
        .put_bucket_encryption(&PutBucketEncryptionRequest {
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
                "status code: {}, requestId: {}, algorithm: {}, kmsKeyId: {:?}, \
                 kmsDataEncryption: {:?}",
                result.status(),
                common::request_id(result.headers()),
                algorithm,
                kms_key_id,
                kms_data_encryption
            );
        }
        Err(e) => {
            common::print_error("PutBucketEncryption", &e);
            std::process::exit(1);
        }
    }
}
