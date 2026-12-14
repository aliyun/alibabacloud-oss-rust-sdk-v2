//! Demonstrates: List every bucket with the ListBuckets paginator.
//!
//! Run: cargo run --bin list_buckets_paginator -- --region <region> \
//!          [--prefix <prefix>] [--page-size <n>]
//!
//! The paginator carries the marker between pages, so the loop reads the whole
//! listing without touching any cursor itself: `has_next()` is the walk, and
//! `next_page()` returns a page or the error that stopped it. `paginator.stream()`
//! is the same walk as a `futures_util::stream::Stream`, for the combinator style.

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::models::ListBucketsRequest;
use alibabacloud_oss_sdk_rust_v2::paginator::Paginator;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() {
        common::print_usage_and_exit(" [--prefix <prefix>] [--page-size <n>]");
    }
    let client = common::create_client(&args);

    // The page size stays the caller's: a paginator never rewrites the request.
    let page_size = common::extra_arg("--page-size").and_then(|v| v.parse::<i32>().ok());
    let mut paginator = client.paginator(ListBucketsRequest {
        prefix: common::extra_arg("--prefix"),
        max_keys: page_size,
        ..Default::default()
    });

    let mut total = 0usize;
    let mut pages = 0usize;
    while paginator.has_next() {
        let page = match paginator.next_page().await {
            Ok(page) => page,
            Err(e) => {
                common::print_error("ListBuckets", &e);
                std::process::exit(1);
            }
        };
        pages += 1;
        for bucket in page.buckets() {
            println!(
                "name: {:?}, location: {:?}, storageClass: {:?}",
                bucket.name, bucket.location, bucket.storage_class
            );
            total += 1;
        }
        println!(
            "page {pages}: requestId {}, isTruncated {}",
            common::request_id(page.headers()),
            page.is_truncated()
        );
    }

    println!("listed {total} buckets over {pages} pages");
}
