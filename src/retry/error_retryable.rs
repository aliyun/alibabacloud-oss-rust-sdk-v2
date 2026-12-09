use std::io;

use super::ErrorRetryable;

pub(super) struct ConnectionErrorRetryable;

// TODO should be rust version of error code
static RETRYABLE_ERROR_STRINGS: &[&str] = &[
    "connection reset",
    "connection refused",
    "use of closed network connection",
    "unexpected EOF reading trailer",
    "transport connection broken",
    "server closed idle connection",
    "bad record MAC",
    "stream error:",
    "tls: use of closed connection",
    "connection was forcibly closed",
    "broken pipe",
    "crc is inconsistent", // oss crc check error pattern
];

impl ErrorRetryable for ConnectionErrorRetryable {
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
        if let Some(io_err) = err.downcast_ref::<io::Error>() {
            if matches!(
                io_err.kind(),
                io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::UnexpectedEof
            ) {
                return true;
            }
        }
        RETRYABLE_ERROR_STRINGS
            .iter()
            .any(|&s| err.to_string().contains(s))
    }
}

#[cfg(test)]
mod tests_connection_error_retryable {
    use super::*;

    #[test]
    fn test_is_error_retryable_connection_reset() {
        let retryable = ConnectionErrorRetryable;
        let err = io::Error::new(io::ErrorKind::ConnectionReset, "connection reset");
        assert!(retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_connection_refused() {
        let retryable = ConnectionErrorRetryable;
        let err = io::Error::new(io::ErrorKind::ConnectionRefused, "connection refused");
        assert!(retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_unexpected_eof() {
        let retryable = ConnectionErrorRetryable;
        let err = io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "unexpected EOF reading trailer",
        );
        assert!(retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_retryable_error_strings() {
        let retryable = ConnectionErrorRetryable;
        let err = io::Error::other("connection was forcibly closed");
        assert!(retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_non_retryable_error() {
        let retryable = ConnectionErrorRetryable;
        let err = io::Error::other("other error");
        assert!(!retryable.is_error_retryable(&err));
    }
}

pub(super) struct HTTPStatusCodeRetryable;

/// retryable HTTP status codes
static RETRY_ERROR_CODES: &[i32] = &[401, 408, 429];

/// Retryable statuses: any 5xx plus the explicit retryable 4xx codes.
fn is_retryable_status(status: i32) -> bool {
    (500..600).contains(&status) || RETRY_ERROR_CODES.contains(&status)
}

impl ErrorRetryable for HTTPStatusCodeRetryable {
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
        if let Some(http_error) = err.downcast_ref::<reqwest::Error>() {
            if let Some(status) = http_error.status() {
                return is_retryable_status(i32::from(status.as_u16()));
            }
        }
        // Service errors carry the HTTP status code of the error response.
        if let Some(service_error) = err.downcast_ref::<crate::ServiceError>() {
            return is_retryable_status(service_error.status_code());
        }
        false
    }
}

#[cfg(test)]
mod tests_http_status_code_retryable {
    use super::*;

    #[test]
    #[ignore = "cannot create a reqwest Error using new()"]
    fn test_is_error_retryable_with_retryable_status_code() {
        // let retryable = HTTPStatusCodeRetryable;
        // let err = reqwest::Error::new(reqwest::StatusCode::UNAUTHORIZED,
        // None); assert!(retryable.is_error_retryable(&err));
    }

    #[test]
    #[ignore = "cannot create a reqwest Error using new()"]
    fn test_is_error_retryable_with_non_retryable_status_code() {
        // let retryable = HTTPStatusCodeRetryable;
        // let err = reqwest::Error::new(reqwest::StatusCode::NOT_FOUND, None);
        // assert!(!retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_with_non_http_error() {
        let retryable = HTTPStatusCodeRetryable;
        let err = std::io::Error::other("Some error");
        assert!(!retryable.is_error_retryable(&err));
    }

    /// Builds a service error with the given HTTP status code.
    fn service_error(status_code: i32) -> crate::ServiceError {
        crate::ServiceError::new(
            status_code,
            String::new(),
            std::collections::HashMap::new(),
            crate::Headers::new(),
            bytes::Bytes::new(),
        )
    }

    #[test]
    fn test_is_error_retryable_with_service_error() {
        let retryable = HTTPStatusCodeRetryable;
        assert!(retryable.is_error_retryable(&service_error(429)));
        assert!(retryable.is_error_retryable(&service_error(500)));
        assert!(retryable.is_error_retryable(&service_error(503)));
        assert!(!retryable.is_error_retryable(&service_error(404)));
    }
}

pub(super) struct ServiceErrorCodeRetryable;

// TODO fix RequestTimeTooSkewed by client
static RETRY_SERVICE_ERROR_CODES: &[&str] = &[
    "RequestTimeTooSkewed", // AWS S3
    "BadRequest",
];

impl ErrorRetryable for ServiceErrorCodeRetryable {
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
        // A service error exposes its code directly, so compare it instead of
        // scanning the display text.
        if let Some(service_error) = err.downcast_ref::<crate::ServiceError>() {
            return RETRY_SERVICE_ERROR_CODES.contains(&service_error.error_code());
        }
        let err_code = err.to_string();
        RETRY_SERVICE_ERROR_CODES
            .iter()
            .any(|code| err_code.contains(code))
    }
}

#[cfg(test)]
mod tests_service_error_code_retryable {
    use super::*;

    /// Builds a service error whose body carries the given fields.
    fn service_error(fields: &[(&str, &str)]) -> crate::ServiceError {
        crate::ServiceError::new(
            403,
            String::new(),
            fields
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
            crate::Headers::new(),
            bytes::Bytes::new(),
        )
    }

    #[test]
    fn test_is_error_retryable_service_error_matches_the_code_field() {
        let retryable = ServiceErrorCodeRetryable;

        // A retryable code in the message text alone is not enough.
        assert!(!retryable.is_error_retryable(&service_error(&[
            ("Code", "NoSuchKey"),
            ("Message", "RequestTimeTooSkewed"),
        ])));

        assert!(retryable.is_error_retryable(&service_error(&[("Code", "RequestTimeTooSkewed")])));
    }

    #[test]
    fn test_is_error_retryable_with_retryable_error_code() {
        let retryable_error = std::io::Error::other("RequestTimeTooSkewed");
        let retryable = ServiceErrorCodeRetryable;
        assert!(retryable.is_error_retryable(&retryable_error));
    }

    #[test]
    fn test_is_error_retryable_with_non_retryable_error_code() {
        let non_retryable_error = std::io::Error::other("NotFound");
        let retryable = ServiceErrorCodeRetryable;
        assert!(!retryable.is_error_retryable(&non_retryable_error));
    }

    #[test]
    fn test_is_error_retryable_with_unknown_error_code() {
        let unknown_error = std::io::Error::other("UnknownErrorCode");
        let retryable = ServiceErrorCodeRetryable;
        assert!(!retryable.is_error_retryable(&unknown_error));
    }
}
