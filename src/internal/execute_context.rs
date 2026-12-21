use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use crate::ResponseHandler;
use crate::signer::SigningContext;

/// Holds the clock offset measured during an operation. It starts out unset and
/// stays unset until an error response carrying a server time is seen.
pub(crate) struct MeasuredClockOffset {
    offset: AtomicI64,
}

/// The value of [`MeasuredClockOffset`] before anything is measured. A measured
/// offset is a difference between two clocks, never this.
const UNSET_CLOCK_OFFSET: i64 = i64::MIN;

impl MeasuredClockOffset {
    /// An unset slot.
    pub(crate) fn new() -> Self {
        Self {
            offset: AtomicI64::new(UNSET_CLOCK_OFFSET),
        }
    }

    /// Stores a measured offset.
    pub(crate) fn set(&self, offset: i64) {
        self.offset.store(offset, Ordering::Relaxed);
    }

    /// The measured offset, or `None` when nothing was measured.
    pub(crate) fn get(&self) -> Option<i64> {
        let offset = self.offset.load(Ordering::Relaxed);
        (offset != UNSET_CLOCK_OFFSET).then_some(offset)
    }
}

/// Per-operation execution state shared by all middlewares in the stack: the
/// retry limit, the response handlers, the signing context, the clock offset
/// slot and the per-attempt timeouts. Body replayability is not stored here; the
/// retryer reads it from the request body itself.
pub struct ExecuteContext {
    /// Maximum number of attempts (including the first attempt).
    pub retry_max_attempts: u32,
    /// Read/write timeout applied to a single request attempt.
    pub read_write_timeout: Option<Duration>,
    /// Absolute span applied to a single request attempt.
    pub timeout: Option<Duration>,
    /// Signing inputs and outputs for the current attempt.
    pub signing_context: SigningContext,
    /// The clock offset measured during the operation, absent when a clock skew
    /// is not corrected.
    pub clock_offset: Option<Arc<MeasuredClockOffset>>,
    /// Response handlers, service-error handler first.
    pub on_response_message: Vec<ResponseHandler>,
    /// Whether the transport hands the response body out as a stream.
    pub stream_response: bool,
    /// Whether the request body is a transfer, watched for a stall.
    pub stream_request: bool,
}

impl Default for ExecuteContext {
    fn default() -> Self {
        Self {
            retry_max_attempts: 1,
            read_write_timeout: None,
            timeout: None,
            signing_context: SigningContext::default(),
            clock_offset: None,
            on_response_message: Vec::new(),
            stream_response: false,
            stream_request: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_measured_clock_offset_starts_unset() {
        let slot = MeasuredClockOffset::new();
        assert_eq!(slot.get(), None);

        slot.set(3600);
        assert_eq!(slot.get(), Some(3600));

        slot.set(0);
        assert_eq!(slot.get(), Some(0));
    }

    #[test]
    fn test_execute_context_default() {
        let context = ExecuteContext::default();
        assert_eq!(context.retry_max_attempts, 1);
        assert!(context.read_write_timeout.is_none());
        assert!(context.timeout.is_none());
        assert!(context.on_response_message.is_empty());
        assert!(context.signing_context.credentials.is_none());
        assert!(context.clock_offset.is_none());
        assert!(!context.stream_response);
        assert!(!context.stream_request);
    }
}
