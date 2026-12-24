//! Demonstrates: Write an object with a chosen part size, concurrency and object attributes.
//!
//! Run: cargo run --bin create_writable_object_with_options -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use std::time::Duration;

use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::fs::CreateOptions;
use alibabacloud_oss_v2::models::{HeadObjectRequest, PutObjectRequest};
use tokio::io::AsyncWriteExt;

const PART_SIZE: usize = 100 * 1024;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    let mut metadata = std::collections::HashMap::new();
    metadata.insert("source".to_string(), "sample".to_string());
    let options = CreateOptions::default()
        .part_size(PART_SIZE)
        .parallel_num(2)
        .create_parameter(
            PutObjectRequest::default()
                .with_content_type("application/octet-stream")
                .with_metadata(metadata),
        )
        .operation_options(
            OperationOptions::default()
                .with_read_write_timeout(Duration::from_secs(30))
                .with_retry_max_attempts(3),
        );
    let mut file =
        match client.create_writable_object_with_options(&args.bucket, &args.key, &options) {
            Ok(file) => file,
            Err(e) => {
                common::print_error("CreateWritableObjectWithOptions", &e);
                std::process::exit(1);
            }
        };

    // One full part is dispatched as soon as it is filled, and the writes that follow it run
    // while that upload is still in flight.
    let data = vec![0x5au8; PART_SIZE + PART_SIZE / 2];
    if let Err(e) = file.write_all(&data).await {
        let e: common::SampleError = e.into();
        common::print_error("WriteOnlyFile write", &e);
        std::process::exit(1);
    }

    // The tail part is uploaded without joining the object, which leaves the durable offset
    // where the full parts end.
    file.flush().await.unwrap();
    match file.checkpoint() {
        Some(checkpoint) => println!(
            "upload {}, {} confirmed of {} bytes written, part size {}",
            checkpoint.upload_id,
            checkpoint.offset,
            file.position(),
            checkpoint.part_size
        ),
        None => println!("{} bytes written, nothing confirmed yet", file.position()),
    }

    file.shutdown().await.unwrap();
    let object = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&args.bucket)
                .with_key(&args.key),
        )
        .await
        .unwrap();
    println!(
        "closed: length {}, content type {:?}",
        object.content_length(),
        object.content_type()
    );
}
