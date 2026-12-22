//! Demonstrates: Run an agentic request through the generic invoke_operation interface
//! (here: GetAgenticBucket built as a raw OperationInput).
//!
//! Run: cargo run --bin invoke_operation -- --region <region> --account-id <id> \
//!          --bucket <bucket>
//!
//! The raw input carries the `agenticBucket` sub-resource in its query and in the
//! `SubResource` metadata; the short name expands and signs like a modeled request's.

use std::collections::HashMap;
use std::sync::Arc;

use oss_samples_agentic_api::common;

use alibabacloud_oss_v2::{OperationInput, OperationOptions};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> --bucket <bucket>");
    }
    let client = common::create_agentic_client(&args);

    let mut parameters = HashMap::new();
    parameters.insert("agenticBucket".to_string(), String::new());

    let mut input = OperationInput {
        op_name: "GetAgenticBucket".to_string(),
        method: http::Method::GET,
        bucket: Some(args.bucket),
        parameters,
        ..Default::default()
    };
    input
        .op_metadata
        .set("SubResource", Arc::new(vec!["agenticBucket".to_string()]));

    match client
        .invoke_operation(&input, OperationOptions::default())
        .await
    {
        Ok(output) => {
            println!(
                "status code: {}, requestId: {}",
                output.status,
                output.headers.get("x-oss-request-id").unwrap_or("")
            );
            // The whole body is asked for at once; reading chunk by chunk is done on
            // the stream behind ResponseBody::into_body_stream().
            let body = output.body.into_bytes().await.unwrap_or_default();
            println!("body: {}", String::from_utf8_lossy(&body));
        }
        Err(e) => {
            common::print_error("InvokeOperation", &e);
            std::process::exit(1);
        }
    }
}
