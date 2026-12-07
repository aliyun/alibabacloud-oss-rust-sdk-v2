//! Demonstrates: Delete multiple objects in one request (uploads two sample
//! objects first, then deletes them together).
//!
//! Run: cargo run --example delete_multiple_objects -- --region <region> --bucket <bucket>

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::models::{
    Delete, DeleteMultipleObjectsRequest, ObjectIdentifier, PutObjectRequest,
};
use alibabacloud_oss_sdk_rust_v2::RequestBody;

#[tokio::main]
async fn main() {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let client = common::create_client(&args);

    let keys = vec![
        "sample-delete-multiple-1.txt".to_string(),
        "sample-delete-multiple-2.txt".to_string(),
    ];

    // Seed the objects to delete.
    for key in &keys {
        if let Err(e) = client
            .put_object(&PutObjectRequest {
                bucket: Some(args.bucket.clone()),
                key: Some(key.clone()),
                body: Some(RequestBody::from_string("sample".to_string())),
                ..Default::default()
            })
            .await
        {
            common::print_error("PutObject", &e);
            std::process::exit(1);
        }
    }

    match client
        .delete_multiple_objects(&DeleteMultipleObjectsRequest {
            bucket: Some(args.bucket.clone()),
            delete: Some(Delete {
                objects: keys
                    .iter()
                    .map(|k| ObjectIdentifier {
                        key: k.clone(),
                        ..Default::default()
                    })
                    .collect(),
                ..Default::default()
            }),
            ..Default::default()
        })
        .await
    {
        Ok(result) => {
            println!(
                "status code: {}, requestId: {}",
                result.status(),
                common::request_id(result.headers())
            );
            for deleted in result.deleted_objects() {
                println!("deleted: {:?}", deleted.key);
            }
        }
        Err(e) => {
            common::print_error("DeleteMultipleObjects", &e);
            std::process::exit(1);
        }
    }
}
