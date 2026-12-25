//! Report bytes handed to the transport by PutObject's progress callback.
//!
//! Run: cargo run --bin upload_with_progress -- --region <region> --bucket <bucket>

use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::EnvironmentVariableCredentialsProvider;
use alibabacloud_oss_v2::models::{DeleteObjectRequest, PutObjectRequest};
use alibabacloud_oss_v2::{ProgressCallback, RequestBody};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut region = String::new();
    let mut bucket = String::new();
    let mut endpoint = String::new();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--region" => region = args.next().unwrap_or_default(),
            "--bucket" => bucket = args.next().unwrap_or_default(),
            "--endpoint" => endpoint = args.next().unwrap_or_default(),
            "--key" => {
                args.next(); // Accept but ignore the key, as this example generates one.
            }
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() {
        eprintln!("Usage: <sample> --region <region> --bucket <bucket> [--endpoint <endpoint>]");
        std::process::exit(1);
    }
    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);
    let key = format!(
        "samples/progress/{:032x}/upload.bin",
        rand::random::<u128>()
    );
    let data = vec![b'A'; 1024 * 1024];
    let size = data.len() as u64;

    let reported = Arc::new(AtomicU64::new(0));
    let last = Arc::clone(&reported);
    let progress: ProgressCallback = Arc::new(move |increment, transferred, total| {
        last.store(transferred, Ordering::Relaxed);
        if total > 0 {
            let percent = transferred as f64 * 100.0 / total as f64;
            println!("  +{increment}: {transferred} / {total} bytes ({percent:.0}%)");
        } else {
            println!("  +{increment}: {transferred} bytes (total unknown)");
        }
    });

    let request = PutObjectRequest::default()
        .with_bucket(&bucket)
        .with_key(&key)
        .with_forbid_overwrite("true")
        .with_body(RequestBody::from_bytes(data))
        .with_progress(progress);
    println!("Uploading {size} bytes to {key}");
    // A completed callback is not an OSS acknowledgement. Wait for PutObject to succeed.
    let result = client.put_object(&request).await?;

    let mut delete = DeleteObjectRequest::default()
        .with_bucket(&bucket)
        .with_key(&key);
    if !result.version_id().is_empty() {
        delete = delete.with_version_id(result.version_id());
    }
    client.delete_object(&delete).await?;

    let transferred = reported.load(Ordering::Relaxed);
    if transferred != size {
        return Err(format!("callback reported {transferred} bytes, expected {size}").into());
    }
    println!("PutObject succeeded; reported {transferred} bytes and removed {key}");
    Ok(())
}
