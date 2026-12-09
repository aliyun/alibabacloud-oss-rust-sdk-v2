// Integration tests for API model types

use alibabacloud_oss_sdk_rust_v2::{Headers, OperationInput, OperationOutput, RequestBody};

#[test]
fn test_operation_input_default() {
    let input = OperationInput::default();
    assert!(input.bucket.is_none());
    assert!(input.key.is_none());
    assert!(input.body.is_none());
    assert!(input.headers.is_empty());
    assert!(input.parameters.is_empty());
}

#[test]
fn test_operation_input_with_bucket() {
    let input = OperationInput {
        bucket: Some("test-bucket".to_string()),
        ..Default::default()
    };
    assert_eq!(input.bucket, Some("test-bucket".to_string()));
}

#[test]
fn test_operation_input_with_key() {
    let input = OperationInput {
        key: Some("test-key.txt".to_string()),
        ..Default::default()
    };
    assert_eq!(input.key, Some("test-key.txt".to_string()));
}

#[test]
fn test_operation_input_complete() {
    let input = OperationInput {
        bucket: Some("my-bucket".to_string()),
        key: Some("path/to/file.txt".to_string()),
        ..Default::default()
    };
    assert!(input.bucket.is_some());
    assert!(input.key.is_some());
}

#[test]
fn test_operation_input_validate() {
    let mut input = OperationInput {
        op_name: "PutObject".to_string(),
        method: http::Method::PUT,
        bucket: Some("my-bucket".to_string()),
        key: Some("path/to/file.txt".to_string()),
        ..Default::default()
    };
    assert!(input.validate().is_ok());

    input.bucket = Some("Invalid_Bucket".to_string());
    assert!(input.validate().is_err());
}

#[test]
fn test_operation_output_default() {
    let output = OperationOutput::default();
    // 0 means "no response".
    assert_eq!(output.status, 0);
    assert!(output.headers.is_empty());
    assert!(output.body.into_body_stream().is_none());
}

#[test]
fn test_operation_output_with_status() {
    let output = OperationOutput {
        status: 404,
        ..Default::default()
    };
    assert_eq!(output.status, 404);
}

#[test]
fn test_operation_output_with_headers() {
    let headers = Headers::from_iter([("Content-Type", "application/json")]);

    let output = OperationOutput {
        headers,
        ..Default::default()
    };
    assert!(!output.headers.is_empty());
    assert_eq!(
        output.headers.get("Content-Type").unwrap(),
        "application/json"
    );
}

#[tokio::test]
async fn test_request_body_from_string() {
    use futures_util::StreamExt;

    let content = RequestBody::from_string("Hello");
    assert_eq!(content.content_length(), Some(5));
    assert!(!content.is_one_shot());

    let mut data = Vec::new();
    let mut stream = content.span_source();
    while let Some(chunk) = stream.next().await {
        data.extend_from_slice(&chunk.unwrap());
    }
    assert_eq!(data, b"Hello");
}

#[test]
fn test_request_body_from_bytes() {
    let data = bytes::Bytes::from_static(&[1, 2, 3, 4, 5]);
    let content = RequestBody::from_bytes(data.clone());
    assert_eq!(content.content_length(), Some(5));
    assert!(!content.is_one_shot());
}

#[test]
fn test_request_body_one_shot_stream() {
    assert!(!RequestBody::from_string("Hello").is_one_shot());
    assert!(!RequestBody::from_bytes(bytes::Bytes::from_static(b"data")).is_one_shot());

    let stream = futures_util::stream::iter(vec![Ok(bytes::Bytes::from("data"))]);
    let content = RequestBody::from_stream(
        alibabacloud_oss_sdk_rust_v2::ByteStream::new(stream),
        Some(4),
    );
    assert!(content.is_one_shot());
    assert_eq!(content.content_length(), Some(4));
}

#[test]
fn test_operation_input_clone() {
    let input1 = OperationInput {
        bucket: Some("bucket".to_string()),
        key: Some("key".to_string()),
        ..Default::default()
    };

    let input2 = input1.clone();
    assert_eq!(input1.bucket, input2.bucket);
    assert_eq!(input1.key, input2.key);
}
