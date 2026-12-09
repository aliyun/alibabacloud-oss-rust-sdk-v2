// Integration tests for error types

use alibabacloud_oss_sdk_rust_v2::{
    CanceledError, ClientError, DeserializationError, Headers, OperationError, SerializationError,
    ServiceError, new_err_param_invalid, new_err_param_null, new_err_param_required,
    new_err_param_type_not_support,
};
use bytes::Bytes;
use std::collections::HashMap;
use std::error::Error;

/// Builds a service error whose body carries the given fields.
fn service_error(status_code: i32, request_target: &str, fields: &[(&str, &str)]) -> ServiceError {
    ServiceError::new(
        status_code,
        request_target.to_string(),
        fields
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect(),
        Headers::new(),
        Bytes::new(),
    )
}

#[test]
fn test_service_error_creation() {
    let error = service_error(
        404,
        "/bucket",
        &[
            ("Code", "NoSuchBucket"),
            ("Message", "The specified bucket does not exist"),
            ("RequestId", "request-123"),
            ("EC", "0003-00000001"),
        ],
    );

    assert_eq!(error.status_code(), 404);
    assert_eq!(error.error_code(), "NoSuchBucket");
    assert_eq!(error.error_message(), "The specified bucket does not exist");
    assert_eq!(error.request_id(), "request-123");
    assert_eq!(error.ec(), "0003-00000001");
    assert_eq!(error.request_target(), "/bucket");
    assert!(error.snapshot().is_empty());
    assert!(error.timestamp().is_none());
}

#[test]
fn test_service_error_falls_back_to_headers() {
    let mut headers = Headers::new();
    headers.insert("x-oss-request-id", "request-456".to_string());
    headers.insert("x-oss-ec", "0002-00000001".to_string());

    let mut fields = HashMap::new();
    fields.insert("Code".to_string(), "AccessDenied".to_string());

    let error = ServiceError::new(
        403,
        "/bucket/object".to_string(),
        fields,
        headers,
        Bytes::from_static(b"<Error><Code>AccessDenied</Code></Error>"),
    );

    // The body carries no RequestId or EC, so the headers are used.
    assert_eq!(error.error_code(), "AccessDenied");
    assert_eq!(error.error_message(), "");
    assert_eq!(error.request_id(), "request-456");
    assert_eq!(error.ec(), "0002-00000001");
    assert_eq!(error.request_target(), "/bucket/object");
    assert!(error.snapshot().starts_with(b"<Error>"));
}

#[test]
fn test_service_error_display_format() {
    let error = service_error(
        403,
        "/bucket/object",
        &[
            ("Code", "AccessDenied"),
            ("Message", "Access Denied"),
            ("RequestId", "req-456"),
        ],
    );

    let display = format!("{}", error);
    assert!(display.contains("403"));
    assert!(display.contains("AccessDenied"));
    assert!(display.contains("Access Denied"));
    assert!(display.contains("req-456"));
}

#[test]
fn test_service_error_status_code() {
    let error = service_error(
        400,
        "/",
        &[
            ("Code", "BadRequest"),
            ("Message", "Bad Request"),
            ("RequestId", "req-789"),
        ],
    );

    assert_eq!(error.status_code(), 400);
}

#[test]
fn test_service_error_error_code() {
    let error = service_error(
        400,
        "/",
        &[
            ("Code", "InvalidArgument"),
            ("Message", "Invalid argument"),
            ("RequestId", "req-abc"),
        ],
    );

    assert_eq!(error.error_code(), "InvalidArgument");
}

#[test]
fn test_client_error_with_source() {
    let service = service_error(
        500,
        "/",
        &[
            ("Code", "ServiceError"),
            ("Message", "Service failed"),
            ("RequestId", "req-xyz"),
        ],
    );

    let client_error = ClientError::with_source("ClientError", "Client operation failed", service);

    assert!(client_error.source().is_some());
    let source_msg = format!("{}", client_error.source().unwrap());
    assert!(source_msg.contains("ServiceError"));
}

#[test]
fn test_operation_error_chain() {
    let service = service_error(
        500,
        "/bucket",
        &[
            ("Code", "ServiceError"),
            ("Message", "Service failed"),
            ("RequestId", "req-op"),
        ],
    );

    let client_error = ClientError::with_source("ClientError", "Client failed", service);

    let operation_error = OperationError::new("PutObject", client_error);

    assert_eq!(operation_error.operation(), "PutObject");
    assert!(format!("{}", operation_error).contains("PutObject"));
}

#[test]
fn test_deserialization_error_with_snapshot() {
    let inner_error = std::io::Error::other("parse error");
    let snapshot = Bytes::from_static(&[1, 2, 3, 4, 5]);

    let error = DeserializationError::new(inner_error, snapshot.clone());

    assert_eq!(error.snapshot(), &snapshot[..]);
    assert!(format!("{}", error).contains("deserialization failed"));
}

#[test]
fn test_serialization_error() {
    let inner_error = std::io::Error::other("serialize error");

    let error = SerializationError::new(inner_error);

    assert!(format!("{}", error).contains("serialization failed"));
}

#[test]
fn test_canceled_error() {
    let inner_error = std::io::Error::other("canceled");

    let error = CanceledError::new(inner_error);

    assert!(error.canceled_error());
    assert!(format!("{}", error).contains("canceled"));
}

#[test]
fn test_invalid_param_required() {
    let error = new_err_param_required("BucketName");

    assert_eq!(error.field(), "BucketName");
    assert!(format!("{}", error).contains("missing required field"));
    assert!(format!("{}", error).contains("BucketName"));
}

#[test]
fn test_invalid_param_invalid() {
    let error = new_err_param_invalid("ObjectKey");

    assert_eq!(error.field(), "ObjectKey");
    assert!(format!("{}", error).contains("invalid field"));
}

#[test]
fn test_invalid_param_null() {
    let error = new_err_param_null("Region");

    assert_eq!(error.field(), "Region");
    assert!(format!("{}", error).contains("null field"));
}

#[test]
fn test_invalid_param_type_not_support() {
    let error = new_err_param_type_not_support("UploadType");

    assert_eq!(error.field(), "UploadType");
    assert!(format!("{}", error).contains("type not support"));
}

#[test]
fn test_invalid_param_with_context() {
    let mut error = new_err_param_required("FieldName");
    error.set_context("ParentField".to_string());

    assert_eq!(error.field(), "ParentField.FieldName");
}

#[test]
fn test_service_error_different_status_codes() {
    let status_codes = vec![400, 401, 403, 404, 500, 503];

    for status in status_codes {
        let error = service_error(
            status,
            "/",
            &[
                ("Code", "SomeCode"),
                ("Message", "Some message"),
                ("RequestId", "req-test"),
            ],
        );

        assert_eq!(error.status_code(), status);
        assert!(format!("{}", error).contains(&status.to_string()));
    }
}

#[test]
fn test_error_trait_implementations() {
    // Test that all error types implement Error trait
    let service = service_error(400, "/", &[("Code", "TestError"), ("Message", "Test")]);

    let _: &dyn std::error::Error = &service;

    let client_error = ClientError::with_source("Test", "Test", Box::new(service));

    let _: &dyn std::error::Error = &client_error;
}
