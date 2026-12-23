//! Demonstrates: Open an object with concurrent prefetch, a version, and request options.
//!
//! Run: cargo run --bin open_object_with_options -- --region <region> --bucket <bucket> --key <key> [--version-id <id>]

use oss_samples_api::common;

use std::io::SeekFrom;
use std::time::Duration;

use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::fs::OpenOptions;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key> [--version-id <id>]");
    }
    let client = common::create_client(&args);

    let mut options = OpenOptions::default()
        .enable_prefetch(true)
        .chunk_size(64 * 1024)
        .prefetch_num(3)
        .prefetch_threshold(0)
        .out_of_order_read_threshold(3)
        .operation_options(
            OperationOptions::default()
                .with_read_write_timeout(Duration::from_secs(30))
                .with_retry_max_attempts(3),
        );
    if let Some(version) = common::extra_arg("--version-id") {
        options = options.version_id(version);
    }

    let mut file = match client
        .open_object_with_options(&args.bucket, &args.key, &options)
        .await
    {
        Ok(file) => file,
        Err(e) => {
            common::print_error("OpenObjectWithOptions", &e);
            std::process::exit(1);
        }
    };
    let len = match file.metadata().content_length() {
        Some(len) => len,
        None => {
            eprintln!("the HEAD stated no length");
            std::process::exit(1);
        }
    };
    println!(
        "opening {} costs one HEAD; the object is {len} bytes, prefetched in ranges of {}",
        args.key,
        64 * 1024
    );

    let mut buffer = [0u8; 8 * 1024];
    let prefix_len = len.min(buffer.len() as u64) as usize;
    if let Err(e) = file.read_exact(&mut buffer[..prefix_len]).await {
        let e: common::SampleError = e.into();
        common::print_error("ReadOnlyFile read prefix", &e);
        std::process::exit(1);
    }
    let sum: u64 = buffer[..prefix_len]
        .iter()
        .map(|&byte| u64::from(byte))
        .sum();
    println!("checksum of the first {prefix_len} bytes: {sum}");

    let middle = len / 2;
    file.seek(SeekFrom::Start(middle)).await.unwrap();
    let count = (len - middle).min(buffer.len() as u64) as usize;
    if let Err(e) = file.read_exact(&mut buffer[..count]).await {
        let e: common::SampleError = e.into();
        common::print_error("ReadOnlyFile read from the middle", &e);
        std::process::exit(1);
    }
    println!(
        "read {count} bytes from the middle, cursor now at {}",
        file.stream_position().await.unwrap()
    );
}
