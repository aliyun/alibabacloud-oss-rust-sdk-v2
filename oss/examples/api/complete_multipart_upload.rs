//! Demonstrates: Complete a multipart upload (initiate + upload parts + complete).
//!
//! Run: cargo run --example complete_multipart_upload -- --region <region> --bucket <bucket> --key <key>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::{
    CompleteMultipartUploadPart, CompleteMultipartUploadRequest, InitiateMultipartUploadRequest,
    UploadPartRequest,
};
use alibabacloud_oss_sdk_rust_v2::BodyContent;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() || args.key.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket> --key <key>");
    }
    let client = common::create_client(&args);

    // Step 1: Initiate multipart upload.
    let init = match client
        .initiate_multipart_upload(&InitiateMultipartUploadRequest {
            bucket: args.bucket.clone(),
            key: args.key.clone(),
            ..Default::default()
        })
        .await
    {
        Ok(result) => result,
        Err(e) => {
            common::print_error("InitiateMultipartUpload", &e);
            std::process::exit(1);
        }
    };
    let upload_id = init.upload_id.expect("uploadId missing");
    println!("uploadId: {}", upload_id);

    // Step 2: Upload two 100KB parts.
    let mut parts = Vec::new();
    for (part_number, byte) in [(1, b'a'), (2, b'b')] {
        let data = vec![byte; 100 * 1024];
        match client
            .upload_part(UploadPartRequest {
                bucket: args.bucket.clone(),
                key: args.key.clone(),
                upload_id: upload_id.clone(),
                part_number,
                body: Some(BodyContent::from_bytes(bytes::Bytes::from(data), None)),
                ..Default::default()
            })
            .await
        {
            Ok(result) => {
                println!("part {} uploaded, etag: {:?}", part_number, result.etag);
                parts.push(CompleteMultipartUploadPart {
                    part_number,
                    etag: result.etag.expect("etag missing"),
                });
            }
            Err(e) => {
                common::print_error(&format!("UploadPart {}", part_number), &e);
                std::process::exit(1);
            }
        }
    }

    // Step 3: Complete the multipart upload.
    match client
        .complete_multipart_upload(&CompleteMultipartUploadRequest {
            bucket: args.bucket.clone(),
            key: args.key.clone(),
            upload_id: upload_id.clone(),
            parts,
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}, bucket: {:?}, key: {:?}, etag: {:?}",
                result.common.status,
                common::request_id(&result.common),
                result.bucket,
                result.key,
                result.etag
            );
        }
        Err(e) => {
            common::print_error("CompleteMultipartUpload", &e);
            std::process::exit(1);
        }
    }
}
