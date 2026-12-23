// Integration tests for retry functionality

use std::io::{Error as IoError, ErrorKind};
use std::sync::Arc;
use std::time::Duration;

use alibabacloud_oss_v2::client::Client;
use alibabacloud_oss_v2::config::Config;
use alibabacloud_oss_v2::credential::AnonymousCredentialsProvider;
use alibabacloud_oss_v2::models::ListObjectsRequest;
use alibabacloud_oss_v2::retry::{NopRetryer, Retryer, Standard};
use alibabacloud_oss_v2::{TransportError, TransportErrorCode};

#[test]
fn test_nop_retryer_max_attempts() {
    let retryer = NopRetryer::new();
    assert_eq!(retryer.max_attempts(), 1);
}

#[test]
fn test_nop_retryer_not_retryable() {
    let retryer = NopRetryer::new();
    let error = IoError::other("test error");

    assert!(!retryer.is_error_retryable(&error));
}

#[test]
fn test_nop_retryer_retry_delay_error() {
    let retryer = NopRetryer::new();
    let error = IoError::other("test error");

    let result = retryer.retry_delay(1, &error);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Not retrying"));
}

#[test]
fn test_standard_retryer_default() {
    let retryer = Standard::default();

    // Default max attempts should be 3
    assert_eq!(retryer.max_attempts(), 3);
}

#[test]
fn test_standard_retryer_custom_max_attempts() {
    let retryer = Standard::default().with_max_attempts(5);

    assert_eq!(retryer.max_attempts(), 5);
}

#[test]
fn test_standard_retryer_connection_error_retryable() {
    let retryer = Standard::default();

    // Connection errors should be retryable
    let connection_error = IoError::new(ErrorKind::ConnectionRefused, "connection refused");
    assert!(retryer.is_error_retryable(&connection_error));

    let connection_reset = IoError::new(ErrorKind::ConnectionReset, "connection reset");
    assert!(retryer.is_error_retryable(&connection_reset));
}

#[test]
fn test_standard_retryer_non_retryable_error() {
    let retryer = Standard::default();

    // Some errors should not be retryable
    let invalid_input = IoError::new(ErrorKind::InvalidInput, "invalid input");
    assert!(!retryer.is_error_retryable(&invalid_input));

    let not_found = IoError::new(ErrorKind::NotFound, "not found");
    assert!(!retryer.is_error_retryable(&not_found));
}

#[test]
fn test_standard_retryer_retry_delay_increases() {
    let retryer = Standard::default();
    let error = IoError::new(ErrorKind::ConnectionRefused, "connection refused");

    let delay1 = retryer.retry_delay(1, &error).unwrap();
    let delay2 = retryer.retry_delay(2, &error).unwrap();
    let delay3 = retryer.retry_delay(3, &error).unwrap();

    // Full jitter draws from [0, base * 2^attempt]: individual draws are
    // random, but the ceiling doubles with each attempt (base = 200ms).
    assert!(delay1 <= Duration::from_millis(400));
    assert!(delay2 <= Duration::from_millis(800));
    assert!(delay3 <= Duration::from_millis(1600));

    // All delays should be reasonable (less than 30 seconds)
    assert!(delay1 < Duration::from_secs(30));
    assert!(delay2 < Duration::from_secs(30));
    assert!(delay3 < Duration::from_secs(30));
}

#[test]
fn test_standard_retryer_max_attempts_behavior() {
    let retryer = Standard::default().with_max_attempts(3);
    let error = IoError::new(ErrorKind::ConnectionRefused, "connection refused");

    // Should allow retries up to max attempts
    for attempt in 1..=3 {
        let result = retryer.retry_delay(attempt, &error);
        assert!(result.is_ok(), "Attempt {} should succeed", attempt);
    }
}

#[test]
fn test_standard_retryer_builder_pattern() {
    let retryer = Standard::default().with_max_attempts(10);

    assert_eq!(retryer.max_attempts(), 10);

    let error = IoError::new(ErrorKind::ConnectionRefused, "connection refused");
    assert!(retryer.is_error_retryable(&error));
}

/// Whether any error of the chain reports a transport timeout.
fn states_a_timeout(err: &(dyn std::error::Error + 'static)) -> bool {
    let mut current = Some(err);
    while let Some(one) = current {
        if matches!(one.downcast_ref::<TransportError>(),
            Some(error) if error.code() == TransportErrorCode::Timeout)
        {
            return true;
        }
        current = one.source();
    }
    false
}

/// A request the service never answers runs out the read/write timeout, and the
/// attempt that met it is retried — the timeout reaches the retryer as a kind of
/// transport failure rather than as a sentence to search for.
#[tokio::test(flavor = "multi_thread")]
async fn a_transport_timeout_is_retried_up_to_the_attempts() {
    use std::net::TcpListener;
    use std::sync::mpsc::RecvTimeoutError;

    let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
    let addr = listener.local_addr().expect("listener address");
    let (stop, heard) = std::sync::mpsc::channel::<()>();
    // Accepts every connection, holds it open without answering, and stops on word from the
    // client. The count it returns is how many attempts reached the wire. Being told when to
    // stop rather than deciding on a length of idle time keeps a socket open for the attempt
    // still running: a listener that gave up early would leave that one reading a reset.
    let server = std::thread::spawn(move || {
        listener
            .set_nonblocking(true)
            .expect("nonblocking listener");
        let mut held = Vec::new();
        loop {
            match listener.accept() {
                Ok((socket, _)) => held.push(socket),
                Err(err) if err.kind() == ErrorKind::WouldBlock => {}
                Err(_) => break,
            }
            // The wait paces the poll of a nonblocking listener, and ends the thread. A
            // connection the thread has not picked up yet waits in the accept queue.
            match heard.recv_timeout(Duration::from_millis(20)) {
                Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
        held.len()
    });

    let client = Client::new(
        &Config::default()
            .with_region("cn-hangzhou")
            .with_endpoint(&format!("http://{addr}"))
            .with_credentials_provider(Arc::new(AnonymousCredentialsProvider::new()))
            .with_retry_max_attempts(3)
            .with_read_write_timeout(Duration::from_millis(200)),
    )
    .expect("a client aimed at the loopback address");

    let request = ListObjectsRequest {
        bucket: Some("bucket".to_string()),
        ..Default::default()
    };
    let err = client
        .list_objects(&request)
        .await
        .expect_err("nothing on the other end answers");
    // Nothing more is wanted from the wire, and a panicked assertion drops `stop`,
    // which ends the thread just the same.
    let _ = stop.send(());
    assert!(states_a_timeout(&*err), "reported as: {err}");
    assert_eq!(
        server.join().expect("the listener stopped"),
        3,
        "the attempts that reached the wire"
    );
}
