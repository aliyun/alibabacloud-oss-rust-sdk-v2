//! Demonstrates: Resume an unfinished write session from a checkpoint.
//!
//! Run: cargo run --bin open_writable_object -- --region <region> --bucket <bucket> --key <key>

use oss_samples_api::common;

use alibabacloud_oss_v2::fs::CreateOptions;
use alibabacloud_oss_v2::models::HeadObjectRequest;
use tokio::io::AsyncWriteExt;

const PART_SIZE: usize = 100 * 1024;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // The first session writes two full parts, keeps the checkpoint a program would store, and
    // ends without closing the handle. The parts stay on the service as an unfinished upload.
    let options = CreateOptions::default().part_size(PART_SIZE);
    let mut file = client
        .create_writable_object_with_options(&args.bucket, &args.key, &options)
        .unwrap();
    file.write_all(&vec![0x11u8; 2 * PART_SIZE]).await.unwrap();
    file.flush().await.unwrap();
    let checkpoint = match file.checkpoint() {
        Some(checkpoint) => checkpoint,
        None => {
            eprintln!("nothing was confirmed, and there is no offset to resume from");
            std::process::exit(1);
        }
    };
    println!(
        "storing upload {} at offset {} of {} bytes written",
        checkpoint.upload_id,
        checkpoint.offset,
        file.position()
    );
    drop(file);

    // The resumed handle reads the confirmed prefix back with ListParts and starts at the stored
    // offset. The caller replays only the input that followed it.
    let resumed_options = CreateOptions::default()
        .part_size(PART_SIZE)
        .parallel_num(1);
    let mut file = match client
        .open_writable_object_with_options(&args.bucket, &args.key, &checkpoint, &resumed_options)
        .await
    {
        Ok(file) => file,
        Err(e) => {
            common::print_error("OpenWritableObjectWithOptions", &e);
            std::process::exit(1);
        }
    };
    println!("resumed at offset {}", file.position());

    let tail = vec![0x22u8; PART_SIZE / 2];
    if let Err(e) = file.write_all(&tail).await {
        let e: common::SampleError = e.into();
        common::print_error("WriteOnlyFile replay tail", &e);
        std::process::exit(1);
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
        "closed after the resume: length {}, etag {:?}",
        object.content_length(),
        object.etag()
    );
}
