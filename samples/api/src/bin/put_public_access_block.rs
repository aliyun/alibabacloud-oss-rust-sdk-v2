//! Demonstrates: Turn Block Public Access on or off for the account.
//!
//! Run: cargo run --bin put_public_access_block -- --region <region> [--enabled <true|false>]

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::{
    PublicAccessBlockConfiguration, PutPublicAccessBlockRequest,
};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() {
        common::print_usage_and_exit(" [--enabled <true|false>]");
    }
    let client = common::create_client(&args);
    // The container carries one flag, and the request carries no bucket: the setting belongs to
    // the account the credentials act for.
    let enabled = common::extra_arg("--enabled").unwrap_or_else(|| "true".to_string());

    match client
        .put_public_access_block(&PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(PublicAccessBlockConfiguration {
                block_public_access: enabled.parse::<bool>().ok(),
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, block public access: {}",
                result.status(),
                common::request_id(result.headers()),
                enabled
            );
        }
        Err(e) => {
            common::print_error("PutPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
