//! Demonstrates: Reset the account-wide Block Public Access setting.
//!
//! Run: cargo run --bin delete_public_access_block -- --region <region>

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::DeletePublicAccessBlockRequest;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() {
        common::print_usage_and_exit("");
    }
    let client = common::create_client(&args);

    match client
        .delete_public_access_block(&DeletePublicAccessBlockRequest::default())
        .await
    {
        Ok(result) => {
            // The reset is answered without a body.
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
        }
        Err(e) => {
            common::print_error("DeletePublicAccessBlock", &e);
            std::process::exit(1);
        }
    }
}
