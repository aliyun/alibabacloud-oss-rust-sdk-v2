//! Demonstrates: Append with creation attributes, confirmed writes and a streamed body.
//!
//! Run: cargo run --bin open_appendable_object_with_options -- --region <region> --bucket <bucket> --key <key>

use std::collections::HashMap;
use std::time::Duration;

use oss_samples_api::common;

use alibabacloud_oss_v2::ByteStream;
use alibabacloud_oss_v2::OperationOptions;
use alibabacloud_oss_v2::RequestBody;
use alibabacloud_oss_v2::fs::AppendOptions;
use alibabacloud_oss_v2::models::{AppendObjectRequest, HeadObjectRequest};
use bytes::Bytes;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    let mut metadata = HashMap::new();
    metadata.insert("source".to_string(), "sample".to_string());

    // create_parameter travels with the append that creates the object, and an object that already
    // exists keeps its own attributes. direct(true) waits for every response, which replaces the
    // AsyncWrite methods with write_bytes and write_stream.
    let options = AppendOptions::default()
        .direct(true)
        .create_parameter(
            AppendObjectRequest::default()
                .with_content_type("text/plain")
                .with_cache_control("no-cache")
                .with_metadata(metadata),
        )
        .operation_options(
            OperationOptions::default()
                .with_read_write_timeout(Duration::from_secs(30))
                .with_retry_max_attempts(3),
        );

    let mut file = match client
        .open_appendable_object_with_options(&args.bucket, &args.key, &options)
        .await
    {
        Ok(file) => file,
        Err(e) => {
            common::print_error("OpenAppendableObjectWithOptions", &e);
            std::process::exit(1);
        }
    };
    println!("opened at position {}", file.position());

    match file.write_bytes(b"hello ").await {
        Ok(written) => println!("wrote {written} bytes, position {}", file.position()),
        Err(e) => {
            let e: common::SampleError = e.into();
            common::print_error("AppendOnlyFile write_bytes", &e);
            std::process::exit(1);
        }
    }

    // A stream needs no known length. One-shot content is sent once, whatever the retry budget is.
    let chunks: Vec<Result<Bytes, Box<dyn std::error::Error + Send + Sync>>> = vec![
        Ok(Bytes::from_static(b"world ")),
        Ok(Bytes::from_static(b"again\n")),
    ];
    let stream = ByteStream::new(futures_util::stream::iter(chunks));
    match file
        .write_stream(RequestBody::from_stream(stream, None))
        .await
    {
        Ok(written) => println!("streamed {written} bytes, position {}", file.position()),
        Err(e) => {
            let e: common::SampleError = e.into();
            common::print_error("AppendOnlyFile write_stream", &e);
            std::process::exit(1);
        }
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
        "length {}, type {:?}, next append position {:?}, content type {:?}, cache control {:?}, \
         meta source {:?}",
        object.content_length(),
        object.object_type(),
        object.next_append_position(),
        object.content_type(),
        object.headers().get("Cache-Control"),
        object.headers().get("x-oss-meta-source")
    );
}
