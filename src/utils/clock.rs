//! The one place the library waits. A wait is either relative (`sleep`, `timeout`)
//! or an absolute [`Deadline`] that can be pushed out while work keeps moving.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

pub(crate) use tokio::time::Instant;

/// The moment now.
pub(crate) fn now() -> Instant {
    tokio::time::Instant::now()
}

/// Waits for `duration`.
pub(crate) async fn sleep(duration: Duration) {
    tokio::time::sleep(duration).await;
}

/// Awaits `future`, yielding `None` when `duration` passes first.
pub(crate) async fn timeout<T>(duration: Duration, future: impl Future<Output = T>) -> Option<T> {
    tokio::time::timeout(duration, future).await.ok()
}

/// A single wait point fixed at an absolute instant, re-aimable while it runs.
/// Awaiting `&mut Deadline` waits for it.
pub(crate) struct Deadline {
    sleep: Option<Pin<Box<tokio::time::Sleep>>>,
}

impl Deadline {
    /// A wait point with no deadline: pending until [`Self::reset`] fixes one.
    pub(crate) fn new() -> Self {
        Self { sleep: None }
    }

    /// Fixes the deadline at `at`, overruling any earlier one, elapsed included.
    pub(crate) fn reset(&mut self, at: Instant) {
        match self.sleep.as_mut() {
            Some(sleep) => sleep.as_mut().reset(at),
            None => self.sleep = Some(Box::pin(tokio::time::sleep_until(at))),
        }
    }

    /// Whether the deadline has passed, handing this poll's waker to the clock.
    pub(crate) fn poll_elapsed(&mut self, cx: &mut Context<'_>) -> bool {
        match self.sleep.as_mut() {
            Some(sleep) => sleep.as_mut().poll(cx).is_ready(),
            None => false,
        }
    }
}

impl Default for Deadline {
    fn default() -> Self {
        Self::new()
    }
}

impl Future for &mut Deadline {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.get_mut().poll_elapsed(cx) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wait point with no deadline stays pending however far time moves.
    #[tokio::test(start_paused = true)]
    async fn a_deadline_awaits_the_deadline_it_was_given() {
        let mut deadline = Deadline::new();
        let _ = tokio::time::advance(Duration::from_secs(3600)).await;
        assert!(
            timeout(Duration::from_millis(10), &mut deadline)
                .await
                .is_none(),
            "an un-aimed wait point stays pending"
        );

        deadline.reset(now() + Duration::from_secs(1));
        (&mut deadline).await;

        // Once past its deadline, a wait point reports ready again and again.
        (&mut deadline).await;

        deadline.reset(now() + Duration::from_secs(2));
        let _ = tokio::time::advance(Duration::from_secs(1)).await;
        assert!(
            timeout(Duration::from_millis(10), &mut deadline)
                .await
                .is_none(),
            "one second of a two second deadline"
        );
        let _ = tokio::time::advance(Duration::from_secs(1)).await;
        (&mut deadline).await;
    }

    #[tokio::test(start_paused = true)]
    async fn timeout_passes_a_value_that_arrives_in_time() {
        assert_eq!(
            timeout(Duration::from_secs(1), std::future::ready(7)).await,
            Some(7)
        );
        let slow = async {
            sleep(Duration::from_secs(2)).await;
            7
        };
        assert_eq!(timeout(Duration::from_secs(1), slow).await, None);
    }
}
