//! Bucket Management Example - Demonstrates OSS bucket management operations
//!
//! Features include:
//! - Create bucket
//! - Get bucket information
//! - Set bucket ACL
//! - Get bucket ACL
//! - List objects in bucket
//!
//! Credentials are read from OSS_ACCESS_KEY_ID / OSS_ACCESS_KEY_SECRET.
//!
//! Run command:
//! ```bash
//! cargo run --example bucket_management -- --region <region> --bucket <bucket>
//! ```

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::{
    models::{
        DeleteObjectRequest, GetBucketAclRequest, GetBucketInfoRequest, ListObjectsV2Request,
        PutObjectRequest,
    },
    BodyContent,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }

    println!("OSS Bucket Management Example");
    println!("===========================================");

    let client = common::create_client(&args);

    // Note: The following examples use the bucket passed via --bucket.
    let test_bucket = args.bucket.clone();

    // Example 1: Get bucket information
    println!("\n1. Get Bucket Information");
    let info_request = GetBucketInfoRequest {
        bucket: test_bucket.clone(),
        ..Default::default()
    };

    match client.get_bucket_info(&info_request).await {
        Ok(result) => {
            println!("   Bucket Information:");
            println!("      Name: {:?}", result.bucket_info.name);
            println!("      Location: {:?}", result.bucket_info.location);
            println!(
                "      Storage class: {:?}",
                result.bucket_info.storage_class
            );
            println!(
                "      Creation date: {:?}",
                result.bucket_info.creation_date
            );
            println!(
                "      Extranet endpoint: {:?}",
                result.bucket_info.extranet_endpoint
            );
            println!(
                "      Intranet endpoint: {:?}",
                result.bucket_info.intranet_endpoint
            );
        }
        Err(e) => {
            println!("   Failed to get bucket information: {}", e);
        }
    }

    // Example 2: Get bucket ACL
    println!("\n2. Get Bucket ACL (Access Control List)");
    let acl_request = GetBucketAclRequest {
        bucket: test_bucket.clone(),
        ..Default::default()
    };

    match client.get_bucket_acl(&acl_request).await {
        Ok(result) => {
            println!("   Bucket ACL: {:?}", result.acl);
        }
        Err(e) => {
            println!("   Failed to get ACL: {}", e);
        }
    }

    // Example 3: Set bucket ACL (use with caution, may require specific permissions)
    println!("\n3. Set Bucket ACL (Demo only, skipped in actual run)");
    println!("   To set ACL, uncomment the code and ensure you have sufficient permissions");

    // Uncomment the code below to actually execute ACL setting
    /*
    let put_acl_request = PutBucketAclRequest {
        bucket: test_bucket.clone(),
        acl: Some(alibabacloud_oss_sdk_rust_v2::AclType::Private), // Private
        ..Default::default()
    };

    match client.put_bucket_acl(&put_acl_request).await {
        Ok(result) => {
            println!("   ACL set successfully");
        }
        Err(e) => {
            println!("   Failed to set ACL: {}", e);
        }
    }
    */
    println!("   Skipping ACL setting");

    // Example 4: List objects in bucket
    println!("\n4. List Objects in Bucket");

    // Create some test objects first
    println!("   Creating test objects...");
    for i in 1..=3 {
        let key = format!("examples/bucket-mgmt/test-object-{}.txt", i);
        let content = format!("This is test object number {}", i);

        let put_request = PutObjectRequest {
            bucket: test_bucket.clone(),
            key: key.clone(),
            body: Some(BodyContent::from_text(content, None)),
            ..Default::default()
        };

        if let Ok(_) = client.put_object(put_request).await {
            println!("   Created test object: {}", key);
        }
    }

    // List objects
    let list_request = ListObjectsV2Request {
        bucket: test_bucket.clone(),
        prefix: Some("examples/bucket-mgmt/".to_string()),
        max_keys: Some(10),
        ..Default::default()
    };

    match client.list_objects_v2(&list_request).await {
        Ok(result) => {
            println!("   Object list:");
            println!("      Total: {}", result.contents.len());
            for obj in &result.contents {
                println!("         - {:?} (Size: {} bytes)", obj.key, obj.size);
            }

            // Clean up test objects
            println!("\n   Cleaning up test objects...");
            for obj in &result.contents {
                let delete_request = DeleteObjectRequest {
                    bucket: test_bucket.clone(),
                    key: obj.key.clone().unwrap_or_default(),
                    ..Default::default()
                };

                if let Ok(_) = client.delete_object(&delete_request).await {
                    println!("      Deleted: {:?}", obj.key);
                }
            }
        }
        Err(e) => {
            println!("   Failed to list objects: {}", e);
        }
    }

    // Example 5: Create bucket (requires specific permissions)
    println!("\n5. Create New Bucket (Demo Only)");
    let new_bucket_name = format!("test-bucket-{}", chrono::Utc::now().timestamp());
    println!("   Suggested bucket name: {}", new_bucket_name);
    println!("   Skipping actual creation (requires appropriate permissions)");

    // Uncomment the code below to actually create bucket
    /*
    let create_request = CreateBucketRequest {
        bucket: new_bucket_name.clone(),
        storage_class: Some(alibabacloud_oss_sdk_rust_v2::StorageClass::Standard),
        ..Default::default()
    };

    match client.create_bucket(&create_request).await {
        Ok(result) => {
            println!("   Successfully created bucket: {}", new_bucket_name);
        }
        Err(e) => {
            println!("   Failed to create bucket: {}", e);
        }
    }
    */

    println!("\n===========================================");
    println!("Bucket management example completed!");

    Ok(())
}
