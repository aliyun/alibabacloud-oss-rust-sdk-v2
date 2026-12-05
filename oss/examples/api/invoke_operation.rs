//! Demonstrates: Call any OSS API through the generic InvokeOperation
//! interface (here: PutObject with raw OperationInput).
//!
//! Run: cargo run --example invoke_operation -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::{BodyContent, OperationInput, OperationOptions};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    let input = OperationInput {
        op_name: "PutObject".to_string(),
        method: http::Method::PUT,
        bucket: Some(args.bucket.clone()),
        key: Some(args.key.clone()),
        body: Some(BodyContent::from_text(
            "hello from InvokeOperation".to_string(),
            None,
        )),
        ..Default::default()
    };

    match client
        .invoke_operation(&input, OperationOptions::default())
        .await
    {
        Ok(output) => {
            println!(
                "status code: {}, requestId: {:?}, etag: {:?}",
                output.status,
                output.headers.get("x-oss-request-id"),
                output.headers.get("etag")
            );
        }
        Err(e) => {
            common::print_error("InvokeOperation", &e);
            std::process::exit(1);
        }
    }
}
