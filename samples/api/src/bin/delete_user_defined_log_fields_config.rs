//! Demonstrates: Delete the custom fields of the real-time logs of a bucket.
//!
//! Run: cargo run --bin delete_user_defined_log_fields_config -- --region <region> --bucket <bucket>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeleteUserDefinedLogFieldsConfigRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    match client
        .delete_user_defined_log_fields_config(&DeleteUserDefinedLogFieldsConfigRequest {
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
        }
        Err(e) => {
            common::print_error("DeleteUserDefinedLogFieldsConfig", &e);
            std::process::exit(1);
        }
    }
}
