//! File Upload Example - Demonstrates various file upload methods
//!
//! Features include:
//! - Upload text content
//! - Upload binary data
//! - Set object metadata
//! - Multipart upload for large files
//!
//! Credentials are read from OSS_ACCESS_KEY_ID / OSS_ACCESS_KEY_SECRET.
//!
//! Run command:
//! ```bash
//! cargo run --example file_upload -- --region <region> --bucket <bucket>
//! ```

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::{
    models::{
        CompleteMultipartUploadPart, CompleteMultipartUploadRequest,
        InitiateMultipartUploadRequest, PutObjectRequest, UploadPartRequest,
    },
    BodyContent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let bucket = args.bucket.clone();

    println!("OSS File Upload Example");
    println!("===========================================");

    let client = common::create_client(&args);

    // Example 1: Upload text string
    println!("\n1. Upload Text String");
    let text_key = "examples/upload/hello.txt";
    let text_content = "This is a simple text used to test the OSS upload feature.";

    let put_request = PutObjectRequest {
        bucket: bucket.clone(),
        key: text_key.to_string(),
        body: Some(BodyContent::from_text(text_content.to_string(), None)),
        ..Default::default()
    };

    match client.put_object(put_request).await {
        Ok(result) => {
            println!(
                "   Text upload successful, ETag: {:?}",
                result.common.headers.get("etag")
            );
        }
        Err(e) => {
            println!("   Upload failed: {}", e);
        }
    }

    // Example 2: Upload byte array
    println!("\n2. Upload Byte Array");
    let binary_key = "examples/upload/data.bin";
    let binary_data = vec![0x48, 0x65, 0x6C, 0x6C, 0x6F]; // ASCII codes of "Hello"

    let put_request = PutObjectRequest {
        bucket: bucket.clone(),
        key: binary_key.to_string(),
        body: Some(BodyContent::from_bytes(binary_data, None)),
        ..Default::default()
    };

    match client.put_object(put_request).await {
        Ok(result) => {
            println!(
                "   Binary data upload successful, ETag: {:?}",
                result.common.headers.get("etag")
            );
        }
        Err(e) => {
            println!("   Upload failed: {}", e);
        }
    }

    // Example 3: Upload with custom metadata
    println!("\n3. Upload with Custom Metadata");
    let metadata_key = "examples/upload/metadata.txt";
    let metadata_content = "File with metadata";

    let mut put_request = PutObjectRequest {
        bucket: bucket.clone(),
        key: metadata_key.to_string(),
        body: Some(BodyContent::from_text(metadata_content.to_string(), None)),
        ..Default::default()
    };

    // Add custom metadata via common.headers
    put_request
        .common
        .headers
        .insert("x-oss-meta-author".to_string(), "OSS SDK User".to_string());
    put_request
        .common
        .headers
        .insert("x-oss-meta-version".to_string(), "1.0.0".to_string());
    put_request.common.headers.insert(
        "x-oss-meta-description".to_string(),
        "Test file for metadata".to_string(),
    );

    match client.put_object(put_request).await {
        Ok(result) => {
            println!("   File with metadata upload successful");
            println!("   ETag: {:?}", result.common.headers.get("etag"));
        }
        Err(e) => {
            println!("   Upload failed: {}", e);
        }
    }

    // Example 4: Multipart upload (simulating large file)
    println!("\n4. Multipart Upload Example");
    let multipart_key = "examples/upload/large-file.bin";

    // Step 1: Initialize multipart upload
    let init_request = InitiateMultipartUploadRequest {
        bucket: bucket.clone(),
        key: multipart_key.to_string(),
        ..Default::default()
    };

    let upload_id = match client.initiate_multipart_upload(&init_request).await {
        Ok(result) => {
            let upload_id = result.upload_id.clone().unwrap_or_default();
            println!(
                "   Multipart upload initialization successful, UploadId: {:?}",
                upload_id
            );
            upload_id
        }
        Err(e) => {
            println!("   Initialization failed: {}", e);
            return Ok(());
        }
    };

    // Step 2: Upload multiple parts
    let mut parts = Vec::new();
    let part_data_1 = vec![1u8; 1024]; // 1KB data
    let part_data_2 = vec![2u8; 1024];

    // Upload part 1
    let upload_part_req_1 = UploadPartRequest {
        bucket: bucket.clone(),
        key: multipart_key.to_string(),
        upload_id: upload_id.clone(),
        part_number: 1,
        body: Some(BodyContent::from_bytes(part_data_1, None)),
        ..Default::default()
    };

    if let Ok(result) = client.upload_part(upload_part_req_1).await {
        println!(
            "   Part 1 upload successful, ETag: {:?}",
            result.common.headers.get("etag")
        );
        parts.push(CompleteMultipartUploadPart {
            part_number: 1,
            etag: result
                .common
                .headers
                .get("etag")
                .map(|s| s.to_string())
                .unwrap_or_default(),
        });
    }

    // Upload part 2
    let upload_part_req_2 = UploadPartRequest {
        bucket: bucket.clone(),
        key: multipart_key.to_string(),
        upload_id: upload_id.clone(),
        part_number: 2,
        body: Some(BodyContent::from_bytes(part_data_2, None)),
        ..Default::default()
    };

    if let Ok(result) = client.upload_part(upload_part_req_2).await {
        println!(
            "   Part 2 upload successful, ETag: {:?}",
            result.common.headers.get("etag")
        );
        parts.push(CompleteMultipartUploadPart {
            part_number: 2,
            etag: result
                .common
                .headers
                .get("etag")
                .map(|s| s.to_string())
                .unwrap_or_default(),
        });
    }

    // Step 3: Complete multipart upload
    let complete_request = CompleteMultipartUploadRequest {
        bucket: bucket.clone(),
        key: multipart_key.to_string(),
        upload_id: upload_id,
        parts: parts,
        ..Default::default()
    };

    match client.complete_multipart_upload(&complete_request).await {
        Ok(result) => {
            println!("   Multipart upload completed!");
            println!("   Final ETag: {:?}", result.common.headers.get("etag"));
            println!("   Object location: {:?}.{:?}", result.bucket, result.key);
        }
        Err(e) => {
            println!("   Failed to complete multipart upload: {}", e);
        }
    }

    println!("\n===========================================");
    println!("File upload example completed!");

    Ok(())
}
