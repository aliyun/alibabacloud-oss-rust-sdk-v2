use bytes::Bytes;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

use super::Headers;

/// The errors that state whether retrying the attempt can succeed.
pub trait RetryableError {
    /// `Some(true)` when a new attempt can succeed, `Some(false)` when it cannot,
    /// and `None` when the error states nothing.
    fn retryability(&self) -> Option<bool>;
}

/// The error returned by the service, built from an error response.
#[derive(Debug)]
pub struct ServiceError {
    pub(crate) status_code: i32,
    pub(crate) fields: HashMap<String, String>,
    pub(crate) headers: Headers,
    pub(crate) snapshot: Bytes,
    pub(crate) request_target: String,
    /// Whether a new attempt can succeed, when the error states it.
    pub(crate) retryable: Option<bool>,
}

impl ServiceError {
    /// Creates a service error. `fields` holds the first-level elements of the
    /// XML `Error` body and `snapshot` the raw body bytes.
    pub fn new(
        status_code: i32,
        request_target: String,
        fields: HashMap<String, String>,
        headers: Headers,
        snapshot: Bytes,
    ) -> Self {
        Self {
            status_code,
            fields,
            headers,
            snapshot,
            request_target,
            retryable: None,
        }
    }

    /// The HTTP status code of the error response (e.g. 403, 404).
    #[inline]
    pub fn status_code(&self) -> i32 {
        self.status_code
    }

    /// The first-level elements extracted from the XML `Error` body.
    #[inline]
    pub fn fields(&self) -> &HashMap<String, String> {
        &self.fields
    }

    /// The error detail named `name`, such as `ServerTime`.
    #[inline]
    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields.get(name).map(String::as_str)
    }

    /// The error code, or `BadErrorResponse` when the body carries none.
    #[inline]
    pub fn error_code(&self) -> &str {
        match self.fields.get("Code") {
            Some(value) => value,
            None => "BadErrorResponse",
        }
    }

    /// The error message.
    #[inline]
    pub fn error_message(&self) -> &str {
        self.field("Message").unwrap_or_default()
    }

    /// The request id, taken from the body and falling back to the
    /// `x-oss-request-id` header.
    #[inline]
    pub fn request_id(&self) -> &str {
        self.field("RequestId")
            .or_else(|| self.headers.get("x-oss-request-id"))
            .unwrap_or_default()
    }

    /// The EC of the error, taken from the body and falling back to the
    /// `x-oss-ec` header.
    #[inline]
    pub fn ec(&self) -> &str {
        self.field("EC")
            .or_else(|| self.headers.get("x-oss-ec"))
            .unwrap_or_default()
    }

    /// The HTTP response headers, using the same case-insensitive [`Headers`]
    /// container as the result models.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The raw error response body.
    #[inline]
    pub fn snapshot(&self) -> &[u8] {
        &self.snapshot
    }

    /// The time of the error response, read from its `Date` header, and `None`
    /// when that header is absent or malformed.
    #[inline]
    pub fn timestamp(&self) -> Option<DateTime<Utc>> {
        self.headers.as_http_date("Date")
    }

    /// The target of the failed request.
    #[inline]
    pub fn request_target(&self) -> &str {
        &self.request_target
    }
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Error returned by Service. Http Status Code: {}. Error Code: {}. Request Id: {}. \
             Message: {}. EC: {}. Timestamp: {:?}. Request Endpoint: {}.",
            self.status_code,
            self.error_code(),
            self.request_id(),
            self.error_message(),
            self.ec(),
            self.timestamp(),
            self.request_target
        )
    }
}

impl Error for ServiceError {}

impl RetryableError for ServiceError {
    fn retryability(&self) -> Option<bool> {
        self.retryable
    }
}

/// The error reported by the client itself, such as an invalid parameter or a
/// failed credential lookup.
#[derive(Debug)]
pub struct ClientError {
    pub(crate) code: String,
    pub(crate) message: String,
    pub(crate) source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl ClientError {
    /// Creates a client error with the given code and message.
    pub fn new(code: &str, message: &str) -> Self {
        Self {
            code: code.to_string(),
            message: message.to_string(),
            source: None,
        }
    }

    /// Creates a client error whose cause is `source`.
    pub fn with_source<E: Into<Box<dyn std::error::Error + Send + Sync>>>(
        code: &str,
        message: &str,
        source: E,
    ) -> Self {
        Self {
            code: code.to_string(),
            message: message.to_string(),
            source: Some(source.into()),
        }
    }

    /// The client error code, such as `InvalidParameter`.
    #[inline]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The message describing the failure.
    #[inline]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.source {
            Some(source) => write!(f, "client error: {}, {}", self.message, source),
            None => write!(f, "client error: {}", self.message),
        }
    }
}

impl Error for ClientError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        let source = self.source.as_deref()?;
        Some(source)
    }
}

/// The error of a failed operation, naming the operation it came from.
#[derive(Debug)]
pub struct OperationError {
    pub(crate) name: String,
    pub(crate) source: Box<dyn std::error::Error + Send + Sync>,
}

impl OperationError {
    /// Creates an operation error for `name` wrapping `source`.
    pub fn new<E: Into<Box<dyn std::error::Error + Send + Sync>>>(name: &str, source: E) -> Self {
        Self {
            name: name.to_string(),
            source: source.into(),
        }
    }

    /// The name of the operation that failed.
    #[inline]
    pub fn operation(&self) -> &str {
        &self.name
    }
}

impl fmt::Display for OperationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "operation error {}: {}", self.name, self.source)
    }
}

impl Error for OperationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// The error of a response body that could not be deserialized.
#[derive(Debug)]
pub struct DeserializationError {
    pub(crate) source: Box<dyn std::error::Error + Send + Sync>,
    pub(crate) snapshot: Bytes,
}

impl DeserializationError {
    /// Creates a deserialization error, keeping the response `snapshot` for
    /// inspection.
    pub fn new<E: Into<Box<dyn std::error::Error + Send + Sync>>>(
        source: E,
        snapshot: Bytes,
    ) -> Self {
        Self {
            source: source.into(),
            snapshot,
        }
    }

    /// The raw response body that failed to deserialize.
    #[inline]
    pub fn snapshot(&self) -> &[u8] {
        &self.snapshot
    }
}

impl fmt::Display for DeserializationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "deserialization failed: {}", self.source)
    }
}

impl Error for DeserializationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// The error of a request body that could not be serialized.
#[derive(Debug)]
pub struct SerializationError {
    pub(crate) source: Box<dyn std::error::Error + Send + Sync>,
}

impl SerializationError {
    /// Creates a serialization error from the underlying failure.
    pub fn new<E: Into<Box<dyn std::error::Error + Send + Sync>>>(source: E) -> Self {
        Self {
            source: source.into(),
        }
    }
}

impl fmt::Display for SerializationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "serialization failed: {}", self.source)
    }
}

impl Error for SerializationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

/// The error reported when a request is canceled.
#[derive(Debug)]
pub struct CanceledError {
    pub(crate) source: Box<dyn std::error::Error + Send + Sync>,
}

impl CanceledError {
    /// Creates a canceled error from the underlying failure.
    pub fn new<E: Into<Box<dyn std::error::Error + Send + Sync>>>(source: E) -> Self {
        Self {
            source: source.into(),
        }
    }

    /// Marks the error as canceled.
    pub fn canceled_error(&self) -> bool {
        true
    }
}

impl fmt::Display for CanceledError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "canceled: {}", self.source)
    }
}

impl Error for CanceledError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

pub trait InvalidParamErrorTrait: Error + Send + Sync {
    fn field(&self) -> String;
    fn set_context(&mut self, context: String);
}

#[derive(Debug)]
struct InvalidParamErrorImpl {
    pub context: String,
    pub field: String,
    pub reason: String,
}

impl fmt::Display for InvalidParamErrorImpl {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}, {}.", self.reason, self.field())
    }
}

impl Error for InvalidParamErrorImpl {}

impl InvalidParamErrorTrait for InvalidParamErrorImpl {
    fn field(&self) -> String {
        if self.context.is_empty() {
            self.field.clone()
        } else {
            format!("{}.{}", self.context, self.field)
        }
    }

    fn set_context(&mut self, context: String) {
        self.context = context;
    }
}

pub fn new_err_param_required(field: &str) -> Box<dyn InvalidParamErrorTrait> {
    Box::new(InvalidParamErrorImpl {
        context: String::new(),
        field: field.to_string(),
        reason: "missing required field".to_string(),
    })
}

pub fn new_err_param_invalid(field: &str) -> Box<dyn InvalidParamErrorTrait> {
    Box::new(InvalidParamErrorImpl {
        context: String::new(),
        field: field.to_string(),
        reason: "invalid field".to_string(),
    })
}

pub fn new_err_param_null(field: &str) -> Box<dyn InvalidParamErrorTrait> {
    Box::new(InvalidParamErrorImpl {
        context: String::new(),
        field: field.to_string(),
        reason: "null field".to_string(),
    })
}

pub fn new_err_param_type_not_support(field: &str) -> Box<dyn InvalidParamErrorTrait> {
    Box::new(InvalidParamErrorImpl {
        context: String::new(),
        field: field.to_string(),
        reason: "type not support".to_string(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;

    fn service_error(
        status_code: i32,
        request_target: &str,
        fields: &[(&str, &str)],
    ) -> ServiceError {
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

    /// The standard field set used by the display tests.
    const FIELDS: &[(&str, &str)] = &[
        ("Code", "500"),
        ("Message", "Internal Server Error"),
        ("RequestId", "1234567890"),
        ("EC", "EC123"),
    ];

    #[test]
    fn test_service_error_display() {
        let error = service_error(500, "/api/service", FIELDS);

        assert_eq!(
            error.to_string(),
            "Error returned by Service. Http Status Code: 500. Error Code: 500. Request Id: \
             1234567890. Message: Internal Server Error. EC: EC123. Timestamp: None. Request \
             Endpoint: /api/service."
        );
    }

    #[test]
    fn test_service_error_states_no_retryability_until_marked() {
        let mut error = service_error(403, "/api/service", FIELDS);
        assert_eq!(error.retryability(), None);

        error.retryable = Some(true);
        assert_eq!(error.retryability(), Some(true));
    }

    #[test]
    fn test_client_error_display() {
        let error = ClientError::with_source(
            "400",
            "Bad Request",
            Box::new(service_error(
                400,
                "/api/client",
                &[
                    ("Code", "400"),
                    ("Message", "Bad Request"),
                    ("RequestId", "0987654321"),
                    ("EC", "EC456"),
                ],
            )),
        );

        assert_eq!(
            error.to_string(),
            "client error: Bad Request, Error returned by Service. Http Status Code: 400. Error \
             Code: 400. Request Id: 0987654321. Message: Bad Request. EC: EC456. Timestamp: None. \
             Request Endpoint: /api/client."
        );
    }

    #[test]
    fn test_client_error_without_source() {
        let error = ClientError::new("InvalidConfiguration", "endpoint is not set");

        assert_eq!(error.code(), "InvalidConfiguration");
        assert_eq!(error.message(), "endpoint is not set");
        // Without a cause the message is printed once.
        assert_eq!(error.to_string(), "client error: endpoint is not set");
        assert!(error.source().is_none());
    }

    #[test]
    fn test_operation_error_display() {
        let error = OperationError::new(
            "Operation",
            Box::new(ClientError::with_source(
                "500",
                "Internal Server Error",
                Box::new(service_error(
                    500,
                    "/api/operation",
                    &[
                        ("Code", "500"),
                        ("Message", "Internal Server Error"),
                        ("RequestId", "1234567890"),
                        ("EC", "EC123"),
                    ],
                )),
            )),
        );

        assert_eq!(
            error.to_string(),
            "operation error Operation: client error: Internal Server Error, Error returned by \
             Service. Http Status Code: 500. Error Code: 500. Request Id: 1234567890. Message: \
             Internal Server Error. EC: EC123. Timestamp: None. Request Endpoint: /api/operation."
        );
    }

    #[test]
    fn test_deserialization_error_display() {
        let error = DeserializationError::new(
            Box::new(service_error(
                400,
                "/api/deserialization",
                &[
                    ("Code", "400"),
                    ("Message", "Bad Request"),
                    ("RequestId", "0987654321"),
                    ("EC", "EC456"),
                ],
            )),
            Bytes::from_static(&[1, 2, 3]),
        );

        assert_eq!(
            error.to_string(),
            "deserialization failed: Error returned by Service. Http Status Code: 400. Error \
             Code: 400. Request Id: 0987654321. Message: Bad Request. EC: EC456. Timestamp: None. \
             Request Endpoint: /api/deserialization."
        );
    }

    #[test]
    fn test_serialization_error_display() {
        let error = SerializationError::new(Box::new(service_error(
            500,
            "/api/serialization",
            &[
                ("Code", "500"),
                ("Message", "Internal Server Error"),
                ("RequestId", "1234567890"),
                ("EC", "EC123"),
            ],
        )));

        assert_eq!(
            error.to_string(),
            "serialization failed: Error returned by Service. Http Status Code: 500. Error Code: \
             500. Request Id: 1234567890. Message: Internal Server Error. EC: EC123. Timestamp: \
             None. Request Endpoint: /api/serialization."
        );
    }

    #[test]
    fn test_canceled_error_display() {
        let error = CanceledError::new(Box::new(service_error(
            500,
            "/api/canceled",
            &[
                ("Code", "500"),
                ("Message", "Internal Server Error"),
                ("RequestId", "1234567890"),
                ("EC", "EC123"),
            ],
        )));

        assert_eq!(
            error.to_string(),
            "canceled: Error returned by Service. Http Status Code: 500. Error Code: 500. Request \
             Id: 1234567890. Message: Internal Server Error. EC: EC123. Timestamp: None. Request \
             Endpoint: /api/canceled."
        );
    }

    #[test]
    fn test_invalid_param_error_display() {
        let error = InvalidParamErrorImpl {
            context: "Context".to_string(),
            field: "Field".to_string(),
            reason: "invalid value".to_string(),
        };

        assert_eq!(error.to_string(), "invalid value, Context.Field.");
    }

    #[test]
    fn test_new_err_param_required() {
        let error = new_err_param_required("Field");

        assert_eq!(error.field(), "Field");

        assert_eq!(error.to_string(), "missing required field, Field.");
    }

    #[test]
    fn test_new_err_param_invalid() {
        let error = new_err_param_invalid("Field");

        assert_eq!(error.field(), "Field");

        assert_eq!(error.to_string(), "invalid field, Field.");
    }

    #[test]
    fn test_new_err_param_null() {
        let error = new_err_param_null("Field");

        assert_eq!(error.field(), "Field");

        assert_eq!(error.to_string(), "null field, Field.");
    }

    #[test]
    fn test_new_err_param_type_not_support() {
        let error = new_err_param_type_not_support("Field");

        assert_eq!(error.field(), "Field");

        assert_eq!(error.to_string(), "type not support, Field.");
    }

    #[test]
    fn test_service_error_status_code() {
        let error = service_error(
            400,
            "/api/service",
            &[
                ("Code", "400"),
                ("Message", "Bad Request"),
                ("RequestId", "0987654321"),
                ("EC", "EC456"),
            ],
        );
        assert_eq!(error.status_code(), 400);
    }

    #[test]
    fn test_service_error_error_code() {
        let error = service_error(
            400,
            "/api/service",
            &[
                ("Code", "400"),
                ("Message", "Bad Request"),
                ("RequestId", "0987654321"),
                ("EC", "EC456"),
            ],
        );
        assert_eq!(error.error_code(), "400");
    }

    #[test]
    fn test_client_error_source() {
        let inner_error = service_error(
            400,
            "/api/client",
            &[
                ("Code", "400"),
                ("Message", "Bad Request"),
                ("RequestId", "0987654321"),
                ("EC", "EC456"),
            ],
        );
        let error = ClientError::with_source("500", "Internal Server Error", inner_error);
        assert_eq!(
            error.source().unwrap().to_string(),
            "Error returned by Service. Http Status Code: 400. Error Code: 400. Request Id: \
             0987654321. Message: Bad Request. EC: EC456. Timestamp: None. Request Endpoint: \
             /api/client."
        );
    }

    #[test]
    fn test_operation_error_operation() {
        let inner_error = service_error(
            400,
            "/api/operation",
            &[
                ("Code", "400"),
                ("Message", "Bad Request"),
                ("RequestId", "0987654321"),
                ("EC", "EC456"),
            ],
        );
        let error = OperationError::new("Operation", inner_error);
        assert_eq!(error.operation(), "Operation");
    }

    #[test]
    fn test_deserialization_error_source() {
        let inner_error = service_error(
            400,
            "/api/deserialization",
            &[
                ("Code", "400"),
                ("Message", "Bad Request"),
                ("RequestId", "0987654321"),
                ("EC", "EC456"),
            ],
        );
        let error = DeserializationError::new(inner_error, Bytes::new());
        assert_eq!(
            error.source().unwrap().to_string(),
            "Error returned by Service. Http Status Code: 400. Error Code: 400. Request Id: \
             0987654321. Message: Bad Request. EC: EC456. Timestamp: None. Request Endpoint: \
             /api/deserialization."
        );
    }

    #[test]
    fn test_serialization_error_source() {
        let inner_error = service_error(
            500,
            "/api/serialization",
            &[
                ("Code", "500"),
                ("Message", "Internal Server Error"),
                ("RequestId", "1234567890"),
                ("EC", "EC123"),
            ],
        );
        let error = SerializationError::new(inner_error);
        assert_eq!(
            error.source().unwrap().to_string(),
            "Error returned by Service. Http Status Code: 500. Error Code: 500. Request Id: \
             1234567890. Message: Internal Server Error. EC: EC123. Timestamp: None. Request \
             Endpoint: /api/serialization."
        );
    }

    #[test]
    fn test_canceled_error_canceled_error() {
        let inner_error = service_error(
            500,
            "/api/canceled",
            &[
                ("Code", "500"),
                ("Message", "Internal Server Error"),
                ("RequestId", "1234567890"),
                ("EC", "EC123"),
            ],
        );
        let error = CanceledError::new(inner_error);
        assert!(error.canceled_error());
    }

    #[test]
    fn test_invalid_param_error_field() {
        let error = InvalidParamErrorImpl {
            context: "Context".to_string(),
            field: "Field".to_string(),
            reason: "invalid value".to_string(),
        };
        assert_eq!(error.field(), "Context.Field");
    }

    #[test]
    fn test_invalid_param_error_set_context() {
        let mut error = InvalidParamErrorImpl {
            context: "Context".to_string(),
            field: "Field".to_string(),
            reason: "invalid value".to_string(),
        };
        error.set_context("New Context".to_string());
        assert_eq!(error.context, "New Context");
    }

    #[test]
    fn test_new_err_param_required_field() {
        let error = new_err_param_required("Field");
        assert_eq!(error.field(), "Field");
    }

    #[test]
    fn test_new_err_param_invalid_field() {
        let error = new_err_param_invalid("Field");
        assert_eq!(error.field(), "Field");
    }

    #[test]
    fn test_new_err_param_null_field() {
        let error = new_err_param_null("Field");
        assert_eq!(error.field(), "Field");
    }

    #[test]
    fn test_new_err_param_type_not_support_field() {
        let error = new_err_param_type_not_support("Field");
        assert_eq!(error.field(), "Field");
    }
}
