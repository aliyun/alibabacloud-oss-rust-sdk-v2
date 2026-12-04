// Integration tests for API model types

use alibabacloud_oss_sdk_rust_v2::{BodyContent, OperationInput, OperationOutput};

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
    assert_eq!(output.status, http::StatusCode::OK);
    assert!(output.headers.is_empty());
    assert!(output.body.is_none());
    assert!(output.input.is_none());
}

#[test]
fn test_operation_output_with_status() {
    let output = OperationOutput {
        status: http::StatusCode::NOT_FOUND,
        ..Default::default()
    };
    assert_eq!(output.status, http::StatusCode::NOT_FOUND);
}

#[test]
fn test_operation_output_with_headers() {
    let mut headers = std::collections::HashMap::new();
    headers.insert("Content-Type".to_string(), "application/json".to_string());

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

#[test]
fn test_body_content_text_variant() {
    let content = BodyContent::from_text("Hello".to_string(), None);

    match content {
        BodyContent::Text { data, len, .. } => {
            assert_eq!(data, "Hello");
            assert_eq!(len, 5);
        }
        _ => panic!("Expected Text variant"),
    }
}

#[test]
fn test_body_content_bytes_variant() {
    let data = bytes::Bytes::from_static(&[1, 2, 3, 4, 5]);
    let content = BodyContent::from_bytes(data.clone(), None);

    match content {
        BodyContent::Bytes { data: d, len, .. } => {
            assert_eq!(d, data);
            assert_eq!(len, 5);
        }
        _ => panic!("Expected Bytes variant"),
    }
}

#[test]
fn test_body_content_replayable() {
    assert!(BodyContent::from_text("Hello".to_string(), None).is_replayable());
    assert!(BodyContent::from_bytes(bytes::Bytes::from_static(b"data"), None).is_replayable());

    let stream = futures_util::stream::iter(vec![Ok(bytes::Bytes::from("data"))]);
    let content = BodyContent::from_stream(
        alibabacloud_oss_sdk_rust_v2::client::ByteStream::new(stream),
        4,
        None,
    );
    assert!(!content.is_replayable());
    assert!(content.try_clone().is_none());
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
