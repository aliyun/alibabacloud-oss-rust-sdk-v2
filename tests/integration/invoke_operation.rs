// Integration tests for the generic InvokeOperation interface.

use crate::common::*;
use crate::env_config_or_skip;

use alibabacloud_oss_sdk_rust_v2::BodyDataReader;
use alibabacloud_oss_sdk_rust_v2::{OperationInput, OperationOptions, RequestBody};

#[tokio::test]
#[serial_test::serial]
async fn test_invoke_operation_put_get_delete() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);
    let key = unique_key("invoke");
    let content = "raw invoke operation content";

    create_bucket(&client, &bucket).await;

    // PutObject through raw OperationInput.
    let output = client
        .invoke_operation(
            &OperationInput {
                op_name: "PutObject".to_string(),
                method: http::Method::PUT,
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                body: Some(RequestBody::from_string(content.to_string())),
                ..Default::default()
            },
            OperationOptions::default(),
        )
        .await
        .expect("invoke PutObject failed");
    assert_eq!(output.status, 200);
    assert!(output.headers.get("etag").is_some());

    // GetObject through raw OperationInput; read the returned stream.
    let mut output = client
        .invoke_operation(
            &OperationInput {
                op_name: "GetObject".to_string(),
                method: http::Method::GET,
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            OperationOptions::default(),
        )
        .await
        .expect("invoke GetObject failed");
    assert_eq!(output.status, 200);
    let data = output.get_all_data().await.expect("read body failed");
    assert_eq!(data, content.as_bytes());

    // DeleteObject through raw OperationInput.
    let output = client
        .invoke_operation(
            &OperationInput {
                op_name: "DeleteObject".to_string(),
                method: http::Method::DELETE,
                bucket: Some(bucket.clone()),
                key: Some(key.clone()),
                ..Default::default()
            },
            OperationOptions::default(),
        )
        .await
        .expect("invoke DeleteObject failed");
    assert_eq!(output.status, 204);

    delete_bucket(&client, &bucket).await;
}

#[tokio::test]
#[serial_test::serial]
async fn test_invoke_operation_service_error() {
    let cfg = env_config_or_skip!();
    let client = default_client(&cfg);
    let bucket = unique_bucket_name(&cfg.bucket_prefix);

    create_bucket(&client, &bucket).await;

    let err = client
        .invoke_operation(
            &OperationInput {
                op_name: "GetObject".to_string(),
                method: http::Method::GET,
                bucket: Some(bucket.clone()),
                key: Some("no-such-key.txt".to_string()),
                ..Default::default()
            },
            OperationOptions::default(),
        )
        .await
        .expect_err("invoke GetObject for missing key should fail");
    let e = service_error(err.as_ref());
    assert_eq!(e.status_code(), 404);
    assert_eq!(e.error_code(), "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}
