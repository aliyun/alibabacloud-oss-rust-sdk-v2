//! Demonstrates: List every agentic bucket with the ListAgenticBuckets paginator.
//!
//! Run: cargo run --bin list_agentic_buckets_paginator -- --region <region> \
//!          --account-id <id> [--page-size <n>]
//!
//! The paginator carries the continuation token between pages; the loop never touches
//! a cursor.

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::ListAgenticBucketsRequest;
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(" --account-id <id> [--page-size <n>]");
    }
    let client = common::create_agentic_client(&args);

    let mut paginator = client.paginator(ListAgenticBucketsRequest {
        max_keys: common::extra_arg("--page-size").and_then(|v| v.parse::<i32>().ok()),
        ..Default::default()
    });

    let mut total = 0usize;
    let mut pages = 0usize;
    while paginator.has_next() {
        let page = match paginator.next_page().await {
            Ok(page) => page,
            Err(e) => {
                common::print_error("ListAgenticBuckets", &e);
                std::process::exit(1);
            }
        };
        pages += 1;
        for bucket in page.agentic_buckets() {
            println!(
                "name: {:?}, storageClass: {:?}",
                bucket.name, bucket.storage_class
            );
            total += 1;
        }
        println!(
            "page {pages}: requestId {}, isTruncated {}",
            common::request_id(page.headers()),
            page.is_truncated()
        );
    }

    println!("listed {total} agentic buckets over {pages} pages");
}
