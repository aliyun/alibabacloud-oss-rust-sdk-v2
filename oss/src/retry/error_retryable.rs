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
        let err = io::Error::new(io::ErrorKind::Other, "connection was forcibly closed");
        assert!(retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_non_retryable_error() {
        let retryable = ConnectionErrorRetryable;
        let err = io::Error::new(io::ErrorKind::Other, "other error");
        assert!(!retryable.is_error_retryable(&err));
    }
}

pub(super) struct HTTPStatusCodeRetryable;

/// retryable HTTP status codes
static RETRY_ERROR_CODES: &[http::StatusCode] = &[
    http::StatusCode::UNAUTHORIZED,
    http::StatusCode::REQUEST_TIMEOUT,
    http::StatusCode::TOO_MANY_REQUESTS,
];

impl ErrorRetryable for HTTPStatusCodeRetryable {
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
        // Any 5xx plus the explicit retryable 4xx codes.
        if let Some(http_error) = err.downcast_ref::<reqwest::Error>() {
            if let Some(status) = http_error.status() {
                return status.is_server_error() || RETRY_ERROR_CODES.contains(&status);
            }
        }
        // Service errors carry the HTTP status code of the error response.
        if let Some(service_error) = err.downcast_ref::<crate::ServiceError>() {
            return service_error.status_code.is_server_error()
                || RETRY_ERROR_CODES.contains(&service_error.status_code);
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
        let err = std::io::Error::new(std::io::ErrorKind::Other, "Some error");
        assert!(!retryable.is_error_retryable(&err));
    }

    #[test]
    fn test_is_error_retryable_with_service_error() {
        let retryable = HTTPStatusCodeRetryable;
        let mut service_error = crate::ServiceError {
            code: "Throttling".to_string(),
            message: String::new(),
            request_id: String::new(),
            ec: String::new(),
            status_code: http::StatusCode::TOO_MANY_REQUESTS,
            snapshot: Vec::new(),
            timestamp: None,
            request_target: String::new(),
            headers: http::HeaderMap::new(),
        };
        assert!(retryable.is_error_retryable(&service_error));

        service_error.status_code = http::StatusCode::INTERNAL_SERVER_ERROR;
        assert!(retryable.is_error_retryable(&service_error));

        service_error.status_code = http::StatusCode::SERVICE_UNAVAILABLE;
        assert!(retryable.is_error_retryable(&service_error));

        service_error.status_code = http::StatusCode::NOT_FOUND;
        assert!(!retryable.is_error_retryable(&service_error));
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
        let err_code = err.to_string();
        let res = RETRY_SERVICE_ERROR_CODES
            .iter()
            .any(|code| err_code.contains(code));
        res
    }
}

#[cfg(test)]
mod tests_service_error_code_retryable {
    use super::*;

    #[test]
    fn test_is_error_retryable_with_retryable_error_code() {
        let retryable_error =
            std::io::Error::new(std::io::ErrorKind::Other, "RequestTimeTooSkewed");
        let retryable = ServiceErrorCodeRetryable;
        assert!(retryable.is_error_retryable(&retryable_error));
    }

    #[test]
    fn test_is_error_retryable_with_non_retryable_error_code() {
        let non_retryable_error = std::io::Error::new(std::io::ErrorKind::Other, "NotFound");
        let retryable = ServiceErrorCodeRetryable;
        assert!(!retryable.is_error_retryable(&non_retryable_error));
    }

    #[test]
    fn test_is_error_retryable_with_unknown_error_code() {
        let unknown_error = std::io::Error::new(std::io::ErrorKind::Other, "UnknownErrorCode");
        let retryable = ServiceErrorCodeRetryable;
        assert!(!retryable.is_error_retryable(&unknown_error));
    }
}
