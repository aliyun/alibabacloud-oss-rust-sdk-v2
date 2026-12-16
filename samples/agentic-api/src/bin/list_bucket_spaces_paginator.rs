//! Demonstrates: List every bucket space with the ListBucketSpaces paginator.
//!
//! Run: cargo run --bin list_bucket_spaces_paginator -- --region <region> --account-id <id> \
//!          --bucket <bucket> [--prefix <prefix>] [--page-size <n>]

use oss_samples_agentic_api::common;

use alibabacloud_oss_sdk_rust_v2::agentic::ListBucketSpacesRequest;
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.account_id.is_empty() {
        common::print_usage_and_exit(
            " --account-id <id> --bucket <bucket> [--prefix <prefix>] [--page-size <n>]",
        );
    }
    let client = common::create_agentic_client(&args);

    let mut paginator = client.paginator(ListBucketSpacesRequest {
        // The parent is what the listing addresses.
        bucket: Some(args.bucket),
        prefix: common::extra_arg("--prefix"),
        max_keys: common::extra_arg("--page-size").and_then(|v| v.parse::<i32>().ok()),
        ..Default::default()
    });

    let mut total = 0usize;
    let mut pages = 0usize;
    while paginator.has_next() {
        let page = match paginator.next_page().await {
            Ok(page) => page,
            Err(e) => {
                common::print_error("ListBucketSpaces", &e);
                std::process::exit(1);
            }
        };
        pages += 1;
        for space in page.bucket_spaces() {
            println!("name: {:?}, location: {:?}", space.name, space.location);
            total += 1;
        }
        println!(
            "page {pages}: requestId {}, isTruncated {}",
            common::request_id(page.headers()),
            page.is_truncated()
        );
    }

    println!("listed {total} bucket spaces over {pages} pages");
}
