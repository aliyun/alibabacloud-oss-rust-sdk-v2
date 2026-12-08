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
//! Run it from this sample's directory:
//! ```bash
//! cargo run -- --region <region> --bucket <bucket>
//! ```

use oss_samples_api::common;

use alibabacloud_oss_sdk_rust_v2::{
    RequestBody,
    models::{
        DeleteObjectRequest, GetBucketAclRequest, GetBucketInfoRequest, ListObjectsV2Request,
        PutObjectRequest,
    },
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
        bucket: Some(test_bucket.clone()),
        ..Default::default()
    };

    match client.get_bucket_info(&info_request).await {
        Ok(result) => {
            println!("   Bucket Information:");
            if let Some(info) = result.bucket_info.as_ref() {
                println!("      Name: {:?}", info.name);
                println!("      Location: {:?}", info.location);
                println!("      Storage class: {:?}", info.storage_class);
                println!("      Creation date: {:?}", info.creation_date);
                println!("      Extranet endpoint: {:?}", info.extranet_endpoint);
                println!("      Intranet endpoint: {:?}", info.intranet_endpoint);
            }
        }
        Err(e) => {
            println!("   Failed to get bucket information: {}", e);
        }
    }

    // Example 2: Get bucket ACL
    println!("\n2. Get Bucket ACL (Access Control List)");
    let acl_request = GetBucketAclRequest {
        bucket: Some(test_bucket.clone()),
        ..Default::default()
    };

    match client.get_bucket_acl(&acl_request).await {
        Ok(result) => {
            println!("   Bucket ACL: {:?}", result.acl());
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
        acl: Some("private".to_string()), // Private
        ..Default::default()
    };

    match client.put_bucket_acl(put_acl_request).await {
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
        let key = format!("samples/bucket-mgmt/test-object-{}.txt", i);
        let content = format!("This is test object number {}", i);

        let put_request = PutObjectRequest {
            bucket: Some(test_bucket.clone()),
            key: Some(key.clone()),
            body: Some(RequestBody::from_string(content)),
            ..Default::default()
        };

        if client.put_object(&put_request).await.is_ok() {
            println!("   Created test object: {}", key);
        }
    }

    // List objects
    let list_request = ListObjectsV2Request {
        bucket: Some(test_bucket.clone()),
        prefix: Some("samples/bucket-mgmt/".to_string()),
        max_keys: Some(10),
        ..Default::default()
    };

    match client.list_objects_v2(&list_request).await {
        Ok(result) => {
            println!("   Object list:");
            println!("      Total: {}", result.contents().len());
            for obj in result.contents() {
                println!("         - {:?} (Size: {:?} bytes)", obj.key, obj.size);
            }

            // Clean up test objects
            println!("\n   Cleaning up test objects...");
            for obj in result.contents() {
                let delete_request = DeleteObjectRequest {
                    bucket: Some(test_bucket.clone()),
                    key: Some(obj.key.clone().unwrap_or_default()),
                    ..Default::default()
                };

                if client.delete_object(&delete_request).await.is_ok() {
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
    let new_bucket_name = format!(
        "test-bucket-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default()
    );
    println!("   Suggested bucket name: {}", new_bucket_name);
    println!("   Skipping actual creation (requires appropriate permissions)");

    // Uncomment the code below to actually create bucket
    /*
    let create_request = PutBucketRequest {
        bucket: new_bucket_name.clone(),
        create_bucket_configuration: Some(CreateBucketConfiguration {
            storage_class: Some("Standard".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };

    match client.put_bucket(create_request).await {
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
