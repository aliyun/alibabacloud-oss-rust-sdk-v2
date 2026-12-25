//! Quickstart Example - Demonstrates basic OSS SDK functionality
//!
//! Credentials are read from OSS_ACCESS_KEY_ID / OSS_ACCESS_KEY_SECRET.
//!
//! Run it from this sample's directory:
//! ```bash
//! cargo run -- --region <region> --bucket <bucket>
//! ```

use std::sync::Arc;

use alibabacloud_oss_v2::{
    RequestBody,
    client::Client,
    config::Config,
    credential::EnvironmentVariableCredentialsProvider,
    models::{GetBucketInfoRequest, GetObjectRequest, PutObjectRequest},
};
use futures_util::TryStreamExt;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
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
                args.next(); // Accept but ignore the key, as this example uses a fixed one.
            }
            _ => {}
        }
    }
    if region.is_empty() || bucket.is_empty() {
        eprintln!("Usage: <sample> --region <region> --bucket <bucket> [--endpoint <endpoint>]");
        std::process::exit(1);
    }

    println!("OSS SDK Rust Quickstart Example");
    println!("===========================================");
    println!("Region: {}", region);
    println!("Bucket: {}", bucket);
    println!();

    let mut config = Config::default()
        .with_region(&region)
        .with_credentials_provider(Arc::new(EnvironmentVariableCredentialsProvider::new()));
    if !endpoint.is_empty() {
        config = config.with_endpoint(&endpoint);
    }
    let client = Client::from_config(&config);

    // Example 1: Upload object
    println!("Example 1: Upload Object");
    let object_key = "samples/quickstart/hello-oss.txt";
    let content = "Hello, Alibaba Cloud OSS! 🎉";

    let put_request = PutObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(object_key.to_string()),
        body: Some(RequestBody::from_string(content.to_string())),
        ..Default::default()
    };

    match client.put_object(&put_request).await {
        Ok(result) => {
            println!("   Upload successful!");
            println!("   ETag: {:?}", result.headers().get("etag"));
            println!(
                "   Request ID: {}",
                result.headers().get("x-oss-request-id").unwrap_or("N/A")
            );
        }
        Err(e) => {
            println!("   Upload failed: {}", e);
        }
    }
    println!();

    // Example 2: Download object
    println!("Example 2: Download Object");
    let get_request = GetObjectRequest {
        bucket: Some(bucket.clone()),
        key: Some(object_key.to_string()),
        ..Default::default()
    };

    match client.get_object(&get_request).await {
        Ok(mut result) => {
            println!("   Download successful!");
            // The body is a stream; each chunk is taken from the stream the result keeps.
            let mut data: Vec<u8> = Vec::new();
            let mut whole = true;
            loop {
                match result.body_mut().try_next().await {
                    Ok(Some(chunk)) => data.extend_from_slice(&chunk),
                    Ok(None) => break,
                    Err(e) => {
                        println!("   Failed to read content: {}", e);
                        whole = false;
                        break;
                    }
                }
            }
            // The bytes are the whole object only after the read reached the end.
            if whole {
                println!("   Content: {}", String::from_utf8_lossy(&data));
                println!("   Size: {} bytes", data.len());
            }
        }
        Err(e) => {
            println!("   Download failed: {}", e);
        }
    }
    println!();

    // Example 3: Get bucket information
    println!("Example 3: Get Bucket Information");
    let info_request = GetBucketInfoRequest {
        bucket: Some(bucket.clone()),
        ..Default::default()
    };

    match client.get_bucket_info(&info_request).await {
        Ok(result) => {
            println!("   Successfully retrieved bucket information!");
            if let Some(info) = result.bucket_info.as_ref() {
                println!("   Bucket name: {:?}", info.name);
                println!("   Creation date: {:?}", info.creation_date);
                println!("   Storage class: {:?}", info.storage_class);
                println!("   Location: {:?}", info.location);
            }
        }
        Err(e) => {
            println!("   Failed to get bucket information: {}", e);
        }
    }
    println!();

    println!("===========================================");
    println!("Quickstart example completed!");

    Ok(())
}
