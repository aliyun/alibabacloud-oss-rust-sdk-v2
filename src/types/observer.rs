//! Body observers: a [`StreamObserver`] sees the chunks a request body yields as
//! the transport takes them, and a [`ProgressListener`] is the report a caller
//! hands to a request.
//!
//! [`crate::TeeContent`] drives them once per HTTP attempt, which is why every
//! observer has to undo what the interrupted attempt accumulated in
//! [`StreamObserver::on_reset`].

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::utils::calc_crc64;

/// Reports the byte-level progress of a transfer. Closures implement it, so a
/// `Fn(u64, u64, i64) + Send + Sync` can be boxed as a [`ProgressCallback`].
pub trait ProgressListener: Send + Sync {
    /// `increment` bytes were handed to the transport, `transferred` in all, of
    /// a `total` that is `-1` when the size is unknown.
    fn on_progress(&self, increment: u64, transferred: u64, total: i64);
}

impl<F> ProgressListener for F
where
    F: Fn(u64, u64, i64) + Send + Sync,
{
    fn on_progress(&self, increment: u64, transferred: u64, total: i64) {
        self(increment, transferred, total);
    }
}

/// The progress callback carried by a request.
///
/// ```
/// # use alibabacloud_oss_v2::{ProgressCallback, ProgressListener};
/// # use std::sync::Arc;
/// # use std::sync::atomic::{AtomicU64, Ordering};
/// let last = Arc::new(AtomicU64::new(0));
/// let seen = last.clone();
/// let callback: ProgressCallback =
///     Arc::new(move |_increment, transferred, _total| {
///         seen.store(transferred, Ordering::Relaxed);
///     });
/// callback.on_progress(4, 4, 10);
/// assert_eq!(last.load(Ordering::Relaxed), 4);
/// ```
pub type ProgressCallback = Arc<dyn ProgressListener>;

/// Sees the chunks a [`crate::ByteContent`] yields, once per HTTP attempt.
pub(crate) trait StreamObserver: Send + Sync {
    /// A chunk is about to be handed to the transport.
    fn on_data(&self, data: &[u8]);

    /// A new attempt starts reading from the beginning, so anything accumulated
    /// for the previous one is dropped.
    fn on_reset(&self);
}

/// Accumulates the CRC64 of the chunks it is given.
pub(crate) struct Crc64Observer {
    init: u64,
    value: AtomicU64,
}

impl Crc64Observer {
    /// Starts from `init`, the CRC64 of the bytes that precede the body.
    pub(crate) fn new(init: u64) -> Self {
        Self {
            init,
            value: AtomicU64::new(init),
        }
    }

    pub(crate) fn crc(&self) -> u64 {
        self.value.load(Ordering::Acquire)
    }
}

impl StreamObserver for Crc64Observer {
    fn on_data(&self, data: &[u8]) {
        let mut value = self.value.load(Ordering::Acquire);
        loop {
            match self.value.compare_exchange_weak(
                value,
                calc_crc64(value, data),
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return,
                Err(current) => value = current,
            }
        }
    }

    fn on_reset(&self) {
        self.value.store(self.init, Ordering::Release);
    }
}

/// Forwards the chunks it is given to a [`ProgressListener`].
///
/// A retry does not report bytes it already reported: the total keeps the
/// high-water mark across attempts and only advances past it, and an increment
/// counts the bytes above that mark.
pub(crate) struct ProgressObserver {
    callback: ProgressCallback,
    total: i64,
    transferred: AtomicU64,
    reported: AtomicU64,
}

impl ProgressObserver {
    pub(crate) fn new(callback: ProgressCallback, total: Option<u64>) -> Self {
        Self {
            callback,
            total: total.map_or(-1, |value| value as i64),
            transferred: AtomicU64::new(0),
            reported: AtomicU64::new(0),
        }
    }
}

impl StreamObserver for ProgressObserver {
    fn on_data(&self, data: &[u8]) {
        let increment = data.len() as u64;
        let transferred = self.transferred.fetch_add(increment, Ordering::Relaxed) + increment;
        let previous = self.reported.fetch_max(transferred, Ordering::Relaxed);
        if transferred > previous {
            // Bytes the interrupted attempt already reported stay out of the increment.
            self.callback
                .on_progress(transferred - previous, transferred, self.total);
        }
    }

    fn on_reset(&self) {
        self.transferred.store(0, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::body::BODY_CHUNK_SIZE;
    use std::sync::Mutex;

    #[test]
    fn crc64_observer_seeds_resets_and_accumulates() {
        let data: Vec<u8> = (0..2 * BODY_CHUNK_SIZE + 7).map(|i| i as u8).collect();
        let observer = Crc64Observer::new(0);

        observer.on_data(&data[..BODY_CHUNK_SIZE]);
        observer.on_data(&data[BODY_CHUNK_SIZE..]);
        assert_eq!(observer.crc(), calc_crc64(0, &data));

        observer.on_reset();
        assert_eq!(observer.crc(), 0);

        // A seeded observer continues from the bytes that precede the body.
        let seeded = Crc64Observer::new(12345);
        assert_eq!(seeded.crc(), 12345);
        seeded.on_data(&data);
        assert_eq!(seeded.crc(), calc_crc64(12345, &data));
        seeded.on_reset();
        assert_eq!(seeded.crc(), 12345);
    }

    #[test]
    fn progress_observer_does_not_report_bytes_twice() {
        let seen = Arc::new(Mutex::new(Vec::<(u64, u64)>::new()));
        let reported = seen.clone();
        let observer = ProgressObserver::new(
            Arc::new(move |increment, transferred, _total| {
                reported
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push((increment, transferred));
            }),
            Some(10),
        );
        assert_eq!(observer.total, 10);
        assert_eq!(
            ProgressObserver::new(Arc::new(|_, _, _| {}), None).total,
            -1
        );

        observer.on_data(&[0; 4]);
        observer.on_data(&[0; 3]);
        observer.on_reset();
        // The retry has to pass the previous attempt before it reports again.
        observer.on_data(&[0; 5]);
        observer.on_data(&[0; 3]);
        assert_eq!(
            *seen.lock().unwrap_or_else(|error| error.into_inner()),
            [(4, 4), (3, 7), (1, 8)],
            "the chunk that crosses the mark reports the bytes past it, and the increments add up to the total"
        );
    }

    /// An attempt that ends shorter than the one before it does not lower the mark.
    #[test]
    fn progress_observer_keeps_the_mark_of_the_longest_attempt() {
        let seen = Arc::new(Mutex::new(Vec::<(u64, u64)>::new()));
        let reported = seen.clone();
        let observer = ProgressObserver::new(
            Arc::new(move |increment, transferred, _total| {
                reported
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push((increment, transferred));
            }),
            Some(20),
        );

        observer.on_data(&[0; 7]);
        observer.on_reset();
        observer.on_data(&[0; 5]);
        observer.on_reset();
        // The third attempt re-sends bytes the first one reported.
        observer.on_data(&[0; 6]);
        assert_eq!(
            *seen.lock().unwrap_or_else(|error| error.into_inner()),
            [(7, 7)],
            "the reported total does not fall back from 7"
        );

        observer.on_data(&[0; 3]);
        assert_eq!(
            *seen.lock().unwrap_or_else(|error| error.into_inner()),
            [(7, 7), (2, 9)]
        );
    }
}
