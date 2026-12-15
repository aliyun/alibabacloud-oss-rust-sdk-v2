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

/// The words of a TLS failure that name a connection which went stale.
static RETRYABLE_SSL_TEXTS: &[&str] = &["bad record mac", "badrecordmac"];

/// The lowercased text of an error and of everything it was caused by.
fn chain_text(err: &(dyn std::error::Error + 'static)) -> String {
    let mut text = err.to_string().to_lowercase();
    let mut cause = err.source();
    while let Some(current) = cause {
        text.push(' ');
        text.push_str(&current.to_string().to_lowercase());
        cause = current.source();
    }
    text
}

impl ErrorRetryable for ConnectionErrorRetryable {
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool {
        if let Some(transport) = err.downcast_ref::<crate::TransportError>() {
            return match transport.retryability() {
                Some(retryable) => retryable,
                None => RETRYABLE_SSL_TEXTS
                    .iter()
                    .any(|phrase| chain_text(transport).contains(phrase)),
            };
        }
        if let Some(io_err) = err.downcast_ref::<io::Error>() {
            return matches!(
                io_err.kind(),
                io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionAborted
                    | io::ErrorKind::BrokenPipe
                    | io::ErrorKind::TimedOut
                    | io::ErrorKind::HostUnreachable
                    | io::ErrorKind::NetworkUnreachable
                    | io::ErrorKind::NetworkDown
                    | io::ErrorKind::UnexpectedEof
            );
        }
        // A service error is judged by ServiceErrorRetryable.
        if err.downcast_ref::<crate::ServiceError>().is_some() {
            return false;
        }
        // A CRC mismatch is a transfer that did not arrive whole.
        err.downcast_ref::<crate::ClientError>()
            .is_some_and(|error| error.code() == "CRCInconsistent")
    }
}

#[cfg(test)]
mod tests_connection_error_retryable {
    use super::*;

    /// An I/O error of the given kind, carrying the text a real one would state.
    fn io_error(kind: io::ErrorKind, message: &str) -> io::Error {
        io::Error::new(kind, message)
    }

    #[test]
    fn test_is_error_retryable_io_kinds() {
        let retryable = ConnectionErrorRetryable;
        assert!(retryable.is_error_retryable(&io_error(io::ErrorKind::ConnectionReset, "reset")));
        assert!(
            retryable.is_error_retryable(&io_error(io::ErrorKind::ConnectionRefused, "refused"))
        );
        assert!(retryable.is_error_retryable(&io_error(io::ErrorKind::UnexpectedEof, "eof")));
        assert!(retryable.is_error_retryable(&io_error(io::ErrorKind::TimedOut, "timed out")));
        assert!(
            retryable.is_error_retryable(&io_error(io::ErrorKind::ConnectionAborted, "aborted"))
        );
        assert!(retryable.is_error_retryable(&io_error(io::ErrorKind::BrokenPipe, "pipe")));
        assert!(
            retryable.is_error_retryable(&io_error(io::ErrorKind::HostUnreachable, "unreachable"))
        );
    }

    #[test]
    fn test_is_error_retryable_io_kind_that_states_nothing() {
        let retryable = ConnectionErrorRetryable;
        assert!(!retryable.is_error_retryable(&io_error(io::ErrorKind::Other, "other error")));
    }

    /// The kind the transport reported decides, except for a TLS failure.
    #[test]
    fn test_the_transport_kind_decides() {
        let retryable = ConnectionErrorRetryable;
        assert_eq!(
            crate::TransportError::new(crate::TransportErrorCode::Timeout, "operation timed out")
                .retryability(),
            Some(true)
        );
        assert!(retryable.is_error_retryable(&crate::TransportError::new(
            crate::TransportErrorCode::SendRecvError,
            "send/receive error"
        )));
        assert!(retryable.is_error_retryable(&crate::TransportError::new(
            crate::TransportErrorCode::PartialTransfer,
            "partial transfer"
        )));
        assert!(!retryable.is_error_retryable(&crate::TransportError::new(
            crate::TransportErrorCode::Unknown,
            "a failure of no kind"
        )));
    }

    /// A handshake the peer refused again is final; a record that says the connection
    /// it arrived on had already gone is a transfer to try again.
    #[test]
    fn test_a_tls_failure_is_judged_by_its_words() {
        let retryable = ConnectionErrorRetryable;
        for text in [
            "received fatal alert: HandshakeFailure",
            "invalid peer certificate: UnknownIssuer",
        ] {
            assert!(
                !retryable.is_error_retryable(&crate::TransportError::new(
                    crate::TransportErrorCode::SslError,
                    text
                )),
                "{text:?} is read as final"
            );
        }
        assert!(retryable.is_error_retryable(&crate::TransportError::new(
            crate::TransportErrorCode::SslError,
            "received fatal alert: BadRecordMac"
        )));
    }

    /// A CRC mismatch is a transfer to try again; the rest of what the client
    /// reports on its own is the caller's to fix.
    #[test]
    fn test_client_errors_by_their_code() {
        let retryable = ConnectionErrorRetryable;
        assert!(retryable.is_error_retryable(&crate::ClientError::new(
            "CRCInconsistent",
            "crc is inconsistent, client 1, server 2"
        )));
        assert!(!retryable.is_error_retryable(&crate::ClientError::new(
            "InvalidParameter",
            "bucket is required"
        )));
    }

    /// A service error is left to `ServiceErrorRetryable`, however it reads.
    #[test]
    fn test_a_service_error_is_left_to_its_own_rule() {
        let retryable = ConnectionErrorRetryable;
        let error = crate::ServiceError::new(
            500,
            String::new(),
            std::collections::HashMap::from([("Code".to_string(), "InternalError".to_string())]),
            crate::Headers::new(),
            bytes::Bytes::new(),
        );
        assert!(!retryable.is_error_retryable(&error));
    }

    /// A text that used to be on the phrase list means nothing on its own, since
    /// the kind of the failure is what decides.
    #[test]
    fn test_other_errors_state_nothing() {
        let retryable = ConnectionErrorRetryable;
        assert!(!retryable.is_error_retryable(&io::Error::other("use of closed connection")));
    }
}
