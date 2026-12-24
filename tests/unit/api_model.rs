// Integration tests for API model types

use alibabacloud_oss_v2::agentic;
use alibabacloud_oss_v2::models::{
    GetObjectRequest, PutBucketVersioningRequest, PutObjectRequest, UploadPartRequest,
    VersioningConfiguration,
};
use alibabacloud_oss_v2::{Headers, OperationInput, OperationOutput, RequestBody};
use std::collections::HashMap;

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
    let content = RequestBody::from_stream(alibabacloud_oss_v2::ByteStream::new(stream), Some(4));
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

#[test]
fn test_request_setters_take_borrowed_and_owned_strings() {
    let request = PutObjectRequest::default()
        .with_bucket("borrowed-bucket")
        .with_key(String::from("owned-key.txt"));
    assert_eq!(request.bucket, Some("borrowed-bucket".to_string()));
    assert_eq!(request.key, Some("owned-key.txt".to_string()));
}

#[test]
fn test_request_setter_keeps_the_last_value() {
    let request = GetObjectRequest::default()
        .with_bucket("first-bucket")
        .with_bucket("second-bucket")
        .with_range("bytes=0-9")
        .with_range("bytes=10-19");
    assert_eq!(request.bucket, Some("second-bucket".to_string()));
    assert_eq!(request.range, Some("bytes=10-19".to_string()));
}

#[test]
fn test_request_leaves_unset_fields_at_their_default() {
    let request = GetObjectRequest::default().with_bucket("example-bucket");
    assert!(request.key.is_none());
    assert!(request.range.is_none());
    assert!(request.if_match.is_none());
    assert!(request.get_headers().is_empty());
    assert!(request.get_parameters().is_empty());
}

#[test]
fn test_request_setters_take_number_and_id_fields() {
    let request = UploadPartRequest::default()
        .with_part_number(3)
        .with_upload_id("example-upload-id");
    assert_eq!(request.part_number, Some(3));
    assert_eq!(request.upload_id, Some("example-upload-id".to_string()));

    let request = PutObjectRequest::default().with_content_length(1024);
    assert_eq!(request.content_length, Some(1024));
}

#[test]
fn test_request_body_setter_takes_a_request_body() {
    let request = PutObjectRequest::default()
        .with_key("data.bin")
        .with_body(RequestBody::from_bytes(b"payload".to_vec()));
    assert_eq!(request.body.as_ref().unwrap().content_length(), Some(7));
}

#[test]
fn test_request_map_field_setter_replaces_the_map() {
    let mut metadata = HashMap::new();
    metadata.insert("key".to_string(), "value".to_string());
    let request = PutObjectRequest::default().with_metadata(metadata);
    assert_eq!(request.metadata.get("key"), Some(&"value".to_string()));

    let request = PutObjectRequest::default()
        .with_key("data.bin")
        .with_metadata(HashMap::new());
    assert!(request.metadata.is_empty());
}

#[test]
fn test_request_nested_field_setter_takes_the_configuration() {
    let request = PutBucketVersioningRequest::default()
        .with_bucket("example-bucket")
        .with_versioning_configuration(VersioningConfiguration {
            status: Some("Enabled".to_string()),
        });
    assert_eq!(
        request
            .versioning_configuration
            .as_ref()
            .and_then(|c| c.status.as_deref()),
        Some("Enabled")
    );
}

#[test]
fn test_agentic_request_setters_chain() {
    let request = agentic::PutAgenticBucketAclRequest::default()
        .with_bucket("example-agentic-bucket")
        .with_acl("private");
    assert_eq!(request.bucket, Some("example-agentic-bucket".to_string()));
    assert_eq!(request.acl, Some("private".to_string()));
}

#[test]
fn test_request_setters_keep_the_operation_options_of_the_common_bag() {
    let mut request = PutObjectRequest::default().with_key("data.bin");
    request.set_header("x-oss-test-header", "value");
    request.set_parameter("x-oss-test-parameter", "value");
    let request = request.with_bucket("example-bucket");
    assert_eq!(
        request.get_headers().get("x-oss-test-header"),
        Some(&"value".to_string())
    );
    assert_eq!(
        request.get_parameters().get("x-oss-test-parameter"),
        Some(&"value".to_string())
    );
    assert_eq!(request.key, Some("data.bin".to_string()));
    assert_eq!(request.bucket, Some("example-bucket".to_string()));
}
