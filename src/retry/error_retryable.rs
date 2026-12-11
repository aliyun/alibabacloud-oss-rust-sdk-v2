use std::io;

use super::ErrorRetryable;
use crate::RetryableError;

/// The status codes of an error response that a new attempt can succeed with,
/// besides any 5xx.
static RETRY_STATUS_CODES: &[i32] = &[401, 408, 429];

/// The error codes of an error response that a new attempt can succeed with.
static RETRY_SERVICE_ERROR_CODES: &[&str] = &["BadRequest"];

/// Decides the retryability of a service error.
pub(super) struct ServiceErrorRetryable;

impl ErrorRetryable for ServiceErrorRetryable {
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
        let Some(service_error) = err.downcast_ref::<crate::ServiceError>() else {
            return false;
        };
        if let Some(retryable) = service_error.retryability() {
            return retryable;
        }
        let status = service_error.status_code();
        (500..600).contains(&status)
            || RETRY_STATUS_CODES.contains(&status)
            || RETRY_SERVICE_ERROR_CODES.contains(&service_error.error_code())
    }
}

#[cfg(test)]
mod tests_service_error_retryable {
    use super::*;

    /// Builds a service error with the given status code and `Code` element.
    fn service_error(status_code: i32, code: &str) -> crate::ServiceError {
        crate::ServiceError::new(
            status_code,
            String::new(),
            std::collections::HashMap::from([("Code".to_string(), code.to_string())]),
            crate::Headers::new(),
            bytes::Bytes::new(),
        )
    }

    #[test]
    fn test_is_error_retryable_with_status_code() {
        let retryable = ServiceErrorRetryable;
        assert!(retryable.is_error_retryable(&service_error(429, "NoSuchKey")));
        assert!(retryable.is_error_retryable(&service_error(500, "InternalError")));
        assert!(retryable.is_error_retryable(&service_error(503, "ServiceUnavailable")));
        assert!(!retryable.is_error_retryable(&service_error(404, "NoSuchKey")));
    }

    #[test]
    fn test_is_error_retryable_with_error_code() {
        let retryable = ServiceErrorRetryable;
        assert!(retryable.is_error_retryable(&service_error(400, "BadRequest")));

        // A retryable code in the message text alone is not enough.
        let error = crate::ServiceError::new(
            403,
            String::new(),
            std::collections::HashMap::from([
                ("Code".to_string(), "NoSuchKey".to_string()),
                ("Message".to_string(), "BadRequest".to_string()),
            ]),
            crate::Headers::new(),
            bytes::Bytes::new(),
        );
        assert!(!retryable.is_error_retryable(&error));
    }

    /// The stated retryability wins whatever the status and code rules say.
    #[test]
    fn test_the_stated_retryability_decides() {
        let retryable = ServiceErrorRetryable;

        // 403 and NoSuchKey are both rejected by the rules; the state accepts it.
        let mut error = service_error(403, "NoSuchKey");
        error.retryable = Some(true);
        assert!(retryable.is_error_retryable(&error));

        // A state that rules the retry out is kept over a retryable status.
        let mut error = service_error(503, "ServiceUnavailable");
        error.retryable = Some(false);
        assert!(!retryable.is_error_retryable(&error));
    }

    #[test]
    fn test_other_errors_state_nothing() {
        let retryable = ServiceErrorRetryable;
        assert!(!retryable.is_error_retryable(&io::Error::other("BadRequest")));
    }
}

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
        // A service error is judged by ServiceErrorRetryable.
        if err.downcast_ref::<crate::ServiceError>().is_some() {
            return false;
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
