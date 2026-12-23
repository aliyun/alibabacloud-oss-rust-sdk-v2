//! Demonstrates: Read an object through a file handle: metadata, sequential read, seek.
//!
//! Run: cargo run --bin open_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use std::io::SeekFrom;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // One HEAD opens the handle; the body arrives as the reads ask for it.
    let mut file = match client.open_object(&args.bucket, &args.key).await {
        Ok(file) => file,
        Err(e) => {
            common::print_error("OpenObject", &e);
            std::process::exit(1);
        }
    };
    println!(
        "length: {:?}, etag: {:?}, version: {:?}",
        file.metadata().content_length(),
        file.metadata().etag(),
        file.metadata().version_id()
    );

    let mut buffer = [0u8; 64];
    let n = match file.read(&mut buffer).await {
        Ok(n) => n,
        Err(e) => {
            let e: common::SampleError = e.into();
            common::print_error("ReadOnlyFile read prefix", &e);
            std::process::exit(1);
        }
    };
    println!("read {n} bytes from the start: {:?}", &buffer[..n]);

    let len = file.seek(SeekFrom::End(0)).await.unwrap();
    let tail_len = len.min(buffer.len() as u64) as usize;
    file.seek(SeekFrom::End(-(tail_len as i64))).await.unwrap();
    if let Err(e) = file.read_exact(&mut buffer[..tail_len]).await {
        let e: common::SampleError = e.into();
        common::print_error("ReadOnlyFile read tail", &e);
        std::process::exit(1);
    }
    println!("read the last {tail_len} bytes: {:?}", &buffer[..tail_len]);
}
