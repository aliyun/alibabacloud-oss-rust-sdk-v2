// Integration tests for the generic InvokeOperation interface.

mod common;

use common::*;

use alibabacloud_oss_sdk_rust_v2::client::BodyDataReader;
use alibabacloud_oss_sdk_rust_v2::{BodyContent, OperationInput, OperationOptions};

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
                body: Some(BodyContent::from_text(content.to_string(), None)),
                ..Default::default()
            },
            OperationOptions::default(),
        )
        .await
        .expect("invoke PutObject failed");
    assert_eq!(output.status, http::StatusCode::OK);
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
    assert_eq!(output.status, http::StatusCode::OK);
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
    assert_eq!(output.status, http::StatusCode::NO_CONTENT);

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
    assert_eq!(e.status_code, http::StatusCode::NOT_FOUND);
    assert_eq!(e.code, "NoSuchKey");

    delete_bucket(&client, &bucket).await;
}
