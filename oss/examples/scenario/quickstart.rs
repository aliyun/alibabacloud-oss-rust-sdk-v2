//! Quickstart Example - Demonstrates basic OSS SDK functionality
//!
//! Credentials are read from OSS_ACCESS_KEY_ID / OSS_ACCESS_KEY_SECRET.
//!
//! Run command:
//! ```bash
//! cargo run --example quickstart -- --region <region> --bucket <bucket>
//! ```

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::{
    models::GetBucketInfoRequest,
    models::{GetObjectRequest, PutObjectRequest},
    BodyContent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let region = args.region.clone();
    let bucket = args.bucket.clone();

    println!("OSS SDK Rust Quickstart Example");
    println!("===========================================");
    println!("Region: {}", region);
    println!("Bucket: {}", bucket);
    println!();

    let client = common::create_client(&args);

    // Example 1: Upload object
    println!("Example 1: Upload Object");
    let object_key = "examples/quickstart/hello-oss.txt";
    let content = "Hello, Alibaba Cloud OSS! 🎉";

    let put_request = PutObjectRequest {
        bucket: bucket.clone(),
        key: object_key.to_string(),
        body: Some(BodyContent::from_text(content.to_string(), None)),
        ..Default::default()
    };

    match client.put_object(put_request).await {
        Ok(result) => {
            println!("   Upload successful!");
            println!("   ETag: {:?}", result.common.headers.get("etag"));
            println!(
                "   Request ID: {}",
                result
                    .common
                    .headers
                    .get("x-oss-request-id")
                    .unwrap_or(&"N/A".to_string())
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
        bucket: bucket.clone(),
        key: object_key.to_string(),
        ..Default::default()
    };

    match client.get_object(&get_request).await {
        Ok(mut result) => {
            println!("   Download successful!");
            // Use BodyDataReader trait to read stream data
            use alibabacloud_oss_sdk_rust_v2::client::BodyDataReader;

            match result.get_all_data().await {
                Ok(data) => {
                    let content = String::from_utf8_lossy(&data);
                    println!("   Content: {}", content);
                    println!("   Size: {} bytes", data.len());
                }
                Err(e) => {
                    println!("   Failed to read content: {}", e);
                }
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
        bucket: bucket.clone(),
        ..Default::default()
    };

    match client.get_bucket_info(&info_request).await {
        Ok(result) => {
            println!("   Successfully retrieved bucket information!");
            println!("   Bucket name: {:?}", result.bucket_info.name);
            println!("   Creation date: {:?}", result.bucket_info.creation_date);
            println!("   Storage class: {:?}", result.bucket_info.storage_class);
            println!("   Location: {:?}", result.bucket_info.location);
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
