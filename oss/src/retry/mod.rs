use std::time::Duration;

pub mod backoff;
mod error_retryable;
mod standard;

pub use self::backoff::*;
pub use self::standard::{RetryOptions, Standard};

pub const DEFAULT_MAX_ATTEMPTS: u32 = 3;
pub const DEFAULT_MAX_BACKOFF: Duration = Duration::from_secs(20);
pub const DEFAULT_BASE_DELAY: Duration = Duration::from_millis(200);

/// Trait for determining if an error is retryable.
pub trait ErrorRetryable: Send + Sync {
    /// Checks if the given error is retryable.
    ///
    /// # Arguments
    ///
    /// * `err` - The error to check.
    ///
    /// # Returns
    ///
    /// Returns `true` if the error is retryable, `false` otherwise.
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool;
}

/// Trait for providing backoff delay between retries.
pub trait BackoffDelayer: Send + Sync {
    /// Calculates the backoff delay for the given retry attempt.
    ///
    /// # Arguments
    ///
    /// * `attempt` - The current retry attempt number.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the backoff delay as a `Duration` if
    /// successful, or an error as a `Box<dyn std::error::Error >` if there was
    /// an error calculating the delay.
    fn backoff_delay(
        &self,
        attempt: u32,
    ) -> Result<Duration, Box<dyn std::error::Error + Send + Sync>>;
}

/// Trait for implementing retry logic.
pub trait Retryer: Send + Sync {
    /// Checks if the given error is retryable.
    ///
    /// # Arguments
    ///
    /// * `err` - The error to check.
    ///
    /// # Returns
    ///
    /// Returns `true` if the error is retryable, `false` otherwise.
    fn is_error_retryable(&self, err: &(dyn std::error::Error + 'static)) -> bool;

    /// Gets the maximum number of retry attempts.
    ///
    /// # Returns
    ///
    /// Returns the maximum number of retry attempts as a `u32`.
    fn max_attempts(&self) -> u32;

    /// Calculates the delay between retries for the given retry attempt and
    /// error.
    ///
    /// # Arguments
    ///
    /// * `attempt` - The current retry attempt number.
    /// * `op_err` - The error that occurred during the operation.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delay as a `Duration` if successful,
    /// or an error as a `Box<dyn std::error::Error >` if there was an error
    /// calculating the delay.
    fn retry_delay(
        &self,
        attempt: u32,
        op_err: &(dyn std::error::Error + 'static),
    ) -> Result<Duration, Box<dyn std::error::Error + Send + Sync>>;
}

/// A retryer implementation that does not perform any retries.
#[derive(Default)]
pub struct NopRetryer;

impl NopRetryer {
    pub fn new() -> Self {
        NopRetryer
    }
}

impl Retryer for NopRetryer {
    /// Determines if the given error is retryable.
    ///
    /// In the case of `NopRetryer`, it always returns `false`.
    fn is_error_retryable(&self, _err: &(dyn std::error::Error + 'static)) -> bool {
        false
    }

    /// Returns the maximum number of attempts allowed.
    ///
    /// In the case of `NopRetryer`, it always returns `1`.
    fn max_attempts(&self) -> u32 {
        1
    }

    /// Returns the delay before the next retry attempt.
    ///
    /// In the case of `NopRetryer`, it always returns an `Err` containing a
    /// `NopRetryError`.
    fn retry_delay(
        &self,
        _attempt: u32,
        _err: &(dyn std::error::Error + 'static),
    ) -> Result<Duration, Box<dyn std::error::Error + Send + Sync>> {
        Err("Not retrying any attempt errors".into())
    }
}

#[cfg(test)]
mod tests_nop_retryer {
    use std::io::Error;
    use std::io::ErrorKind::Other;

    use super::*;

    #[test]
    fn test_nop_retryer() {
        let nop_retryer = NopRetryer;

        // use arbitrary kind of error
        assert!(!nop_retryer.is_error_retryable(&Error::new(Other, "arbitrary error",)));
        assert_eq!(nop_retryer.max_attempts(), 1);
        assert!(nop_retryer
            .retry_delay(1, &Error::new(Other, "arbitrary error"))
            .is_err());
    }
}
