//! Demonstrates: Query the account-wide Block Public Access setting.
//!
//! Run: cargo run --bin get_public_access_block -- --region <region>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::GetPublicAccessBlockRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() {
        common::print_usage_and_exit("");
    }
    let client = common::create_client(&args);

    match client
        .get_public_access_block(&GetPublicAccessBlockRequest::default())
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
            let blocked = result
                .public_access_block_configuration
                .as_ref()
                .and_then(|configuration| configuration.block_public_access);
            println!("block public access: {blocked:?}");
        }
        Err(e) => {
            common::print_error("GetPublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
