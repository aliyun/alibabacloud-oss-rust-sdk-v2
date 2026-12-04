//! Error Handling Example - Demonstrates how to properly handle errors in OSS SDK
//!
//! Features include:
//! - Capture and handle common errors
//! - Retry mechanisms
//! - Error classification and custom error handling
//!
//! Credentials are read from OSS_ACCESS_KEY_ID / OSS_ACCESS_KEY_SECRET.
//!
//! Run command:
//! ```bash
//! cargo run --example error_handling -- --region <region> --bucket <bucket>
//! ```

#[path = "../common/mod.rs"]
mod common;

use alibabacloud_oss_sdk_rust_v2::{
    client::Client,
    models::{GetObjectRequest, PutObjectRequest},
    BodyContent,
};

/// Custom error type
#[derive(Debug)]
#[allow(dead_code)] // illustrative variants, not all constructed in this sample
enum OssAppError {
    NotFound(String),
    PermissionDenied(String),
    NetworkError(String),
    InvalidInput(String),
    Other(String),
}

impl std::fmt::Display for OssAppError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            OssAppError::NotFound(msg) => write!(f, "Resource not found: {}", msg),
            OssAppError::PermissionDenied(msg) => write!(f, "Permission denied: {}", msg),
            OssAppError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            OssAppError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            OssAppError::Other(msg) => write!(f, "Other error: {}", msg),
        }
    }
}

impl std::error::Error for OssAppError {}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = common::parse_args();
    if args.region.is_empty() || args.bucket.is_empty() {
        common::print_usage_and_exit(" --bucket <bucket>");
    }
    let bucket = args.bucket.clone();

    println!("OSS Error Handling Example");
    println!("===========================================");

    let client = common::create_client(&args);

    // Example 1: Handle object not found error
    println!("\n1. Handle Object Not Found (404)");
    let non_existent_key = "examples/error-handling/this-file-does-not-exist.txt";
    let get_request = GetObjectRequest {
        bucket: bucket.clone(),
        key: non_existent_key.to_string(),
        ..Default::default()
    };

    match client.get_object(&get_request).await {
        Ok(_) => {
            println!("   Object exists (this should not happen)");
        }
        Err(e) => {
            println!("   Captured error: {}", e);

            // Service errors carry the parsed OSS error code and message.
            if let Some(service_error) =
                e.downcast_ref::<alibabacloud_oss_sdk_rust_v2::ServiceError>()
            {
                println!("   HTTP status: {}", service_error.status_code);
                println!("   Error code: {}", service_error.code);
                println!("   Error message: {}", service_error.message);
                println!("   Request ID: {}", service_error.request_id);

                if service_error.status_code == http::StatusCode::NOT_FOUND
                    || service_error.code == "NoSuchKey"
                {
                    println!("   This is a 404 error - object does not exist");

                    // Convert to custom error type
                    let app_error = OssAppError::NotFound(format!(
                        "Object '{}' does not exist",
                        non_existent_key
                    ));
                    println!("   Application layer error: {}", app_error);
                }
            }
        }
    }

    // Example 2: Handle invalid input error
    println!("\n2. Handle Invalid Input");

    // Try to upload empty content to invalid path
    let invalid_key = ""; // Empty object name is invalid
    let put_request = PutObjectRequest {
        bucket: bucket.clone(),
        key: invalid_key.to_string(),
        body: Some(BodyContent::from_text("test".to_string(), None)),
        ..Default::default()
    };

    match client.put_object(put_request).await {
        Ok(_) => {
            println!("   Upload successful (this should not happen)");
        }
        Err(e) => {
            println!("   Captured error: {}", e);
            println!("   This is an invalid input error");

            let app_error = OssAppError::InvalidInput("Object name cannot be empty".to_string());
            println!("   Application suggestion: {}", app_error);
        }
    }

    // Example 3: Use Result wrapper for error transformation
    println!("\n3. Error Wrapping and Propagation");

    fn upload_with_validation(
        _client: &Client,
        bucket: String,
        key: String,
        content: String,
    ) -> Result<String, OssAppError> {
        // Validate input
        if key.is_empty() {
            return Err(OssAppError::InvalidInput(
                "Object key cannot be empty".to_string(),
            ));
        }

        if content.is_empty() {
            return Err(OssAppError::InvalidInput(
                "Content cannot be empty".to_string(),
            ));
        }

        // Here we return a Result that will be completed in the future, we need to handle it in async context
        // For demonstration, we directly return Ok
        Ok(format!(
            "Validation passed, preparing to upload: {}/{}",
            bucket, key
        ))
    }

    match upload_with_validation(
        &client,
        bucket.clone(),
        "valid-key".to_string(),
        "valid-content".to_string(),
    ) {
        Ok(msg) => println!("   {}", msg),
        Err(e) => println!("   {}", e),
    }

    // Example 4: Retry logic example
    println!("\n4. Retry Strategy Example");
    println!(
        "   SDK has built-in automatic retry mechanism, can be adjusted through configuration:"
    );
    println!("      - Maximum retry attempts");
    println!("      - Retry delay");
    println!("      - Retryable error types");

    // Configuration example (not actually executed)
    println!("\n   Configuration example code:");
    println!(
        r#"   let config = Config::default()
       .with_retry_max_attempts(3);          // Maximum 3 attempts"#
    );

    // Example 5: Graceful error recovery
    println!("\n5. Graceful Error Recovery Strategy");

    let test_keys = vec![
        "examples/error-handling/existing-object.txt",
        "examples/error-handling/non-existing-1.txt",
        "examples/error-handling/non-existing-2.txt",
    ];

    let mut success_count = 0;
    let mut failure_count = 0;

    for key in test_keys {
        print!("   Processing {}: ", key);

        let get_request = GetObjectRequest {
            bucket: bucket.clone(),
            key: key.to_string(),
            ..Default::default()
        };

        match client.get_object(&get_request).await {
            Ok(_) => {
                println!("Success");
                success_count += 1;
            }
            Err(e) => {
                println!("Failed ({})", e);
                failure_count += 1;

                // Can continue processing next instead of aborting entire program
                continue;
            }
        }
    }

    println!("\n   Statistics:");
    println!("      Success: {} operations", success_count);
    println!("      Failure: {} operations", failure_count);
    println!("   Even if some operations fail, the program can continue running");

    println!("\n===========================================");
    println!("Error handling example completed!");
    println!();
    println!("Best Practices:");
    println!("   1. Always check operation results");
    println!("   2. Classify and handle specific error types");
    println!("   3. Implement appropriate retry mechanisms");
    println!("   4. Record detailed error information for debugging");
    println!("   5. Provide user-friendly error messages");

    Ok(())
}
