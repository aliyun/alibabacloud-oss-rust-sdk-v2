//! Demonstrates: Write an object through a sequential file handle and publish it on close.
//!
//! Run: cargo run --bin create_writable_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_v2::models::HeadObjectRequest;
use tokio::io::AsyncWriteExt;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // Creating the handle sends no request. Data below one part stays in memory, and the
    // object is published by a single PutObject when the handle is closed.
    let mut file = match client.create_writable_object(&args.bucket, &args.key) {
        Ok(file) => file,
        Err(e) => {
            common::print_error("CreateWritableObject", &e);
            std::process::exit(1);
        }
    };
    println!("no request sent yet, cursor at {}", file.position());

    for chunk in 0..3 {
        let data = vec![b'a' + chunk; 4096];
        if let Err(e) = file.write_all(&data).await {
            let e: common::SampleError = e.into();
            common::print_error("WriteOnlyFile write", &e);
            std::process::exit(1);
        }
        println!("wrote {} bytes, cursor at {}", data.len(), file.position());
    }

    if let Err(e) = file.shutdown().await {
        let e: common::SampleError = e.into();
        common::print_error("WriteOnlyFile shutdown", &e);
        std::process::exit(1);
    }

    let object = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&args.bucket)
                .with_key(&args.key),
        )
        .await
        .unwrap();
    println!(
        "closed and published: length {}, etag {:?}",
        object.content_length(),
        object.etag()
    );
}
