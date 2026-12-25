//! Demonstrates: Append to an object through a handle that opens at its end.
//!
//! Run: cargo run --bin open_appendable_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_v2::models::HeadObjectRequest;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // Opening sends one HEAD request. A missing object reports no metadata and starts at 0, and it
    // is created by the first append rather than here.
    let mut file = match client.open_appendable_object(&args.bucket, &args.key).await {
        Ok(file) => file,
        Err(e) => {
            common::print_error("OpenAppendableObject", &e);
            std::process::exit(1);
        }
    };
    println!(
        "opened at position {}, length from HEAD: {:?}",
        file.position(),
        file.metadata().content_length()
    );

    // One write is one AppendObject request. The cursor covers confirmed bytes only, so it moves
    // when the response arrives rather than when the write is accepted.
    for line in ["hello ", "world\n"] {
        if let Err(e) = file.write_all(line.as_bytes()).await {
            let e: common::SampleError = e.into();
            common::print_error("AppendOnlyFile write", &e);
            std::process::exit(1);
        }
    }
    if let Err(e) = file.flush().await {
        let e: common::SampleError = e.into();
        common::print_error("AppendOnlyFile flush", &e);
        std::process::exit(1);
    }
    println!("flushed: {} bytes confirmed", file.position());

    // Closing waits for the last append. Reopening reads the new end back from HEAD, which is how
    // a later session continues the same object.
    file.shutdown().await.unwrap();
    let mut file = match client.open_appendable_object(&args.bucket, &args.key).await {
        Ok(file) => file,
        Err(e) => {
            common::print_error("OpenAppendableObject reopen", &e);
            std::process::exit(1);
        }
    };
    println!("reopened at position {}", file.position());
    file.write_all(b"second session\n").await.unwrap();
    file.shutdown().await.unwrap();
    println!("closed: {} bytes confirmed", file.position());

    // Confirmed bytes are readable while the object stays Appendable.
    let mut reader = client.open_object(&args.bucket, &args.key).await.unwrap();
    let mut data = String::new();
    reader.read_to_string(&mut data).await.unwrap();
    println!("read back through ReadOnlyFile: {:?}", data);

    let object = client
        .head_object(
            &HeadObjectRequest::default()
                .with_bucket(&args.bucket)
                .with_key(&args.key),
        )
        .await
        .unwrap();
    println!(
        "length {}, type {:?}, next append position {:?}, crc64 {:?}",
        object.content_length(),
        object.object_type(),
        object.next_append_position(),
        object.hash_crc64()
    );
}
