//! The clocks the SDK keeps itself: a response body whose chunks stop arriving, an
//! upload the transport stops taking, and the wait for the head that opens a stream.
//! Each is a read/write budget that restarts at every chunk that moves, and reports
//! the phase it was watching.

use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use futures_util::Stream;

use crate::utils::clock::{Deadline, Instant, now};
use crate::{BoxError, TransportError, TransportErrorCode};

/// A timeout one of these clocks raises, worded after the phase it was watching.
fn stalled(what: &str, budget: Duration) -> BoxError {
    Box::new(TransportError::new(
        TransportErrorCode::Timeout,
        &format!(
            "the read/write timeout of {}ms elapsed {}",
            budget.as_millis(),
            what
        ),
    ))
}

/// The wait for the head that opens a stream outlasted the budget.
pub(crate) fn head_stalled(budget: Duration) -> BoxError {
    stalled("before a response head arrived", budget)
}

/// The chunks of a response body stopped arriving.
pub(crate) fn read_stalled(budget: Duration) -> BoxError {
    stalled("with no response body chunk arriving", budget)
}

/// The chunks of a request body stopped being taken by the transport.
pub(crate) fn write_stalled(budget: Duration) -> BoxError {
    stalled("with no request body chunk handed over", budget)
}

/// A response body whose reads restart a deadline every time a chunk arrives.
///
/// The inner stream is polled before the deadline is judged: bytes that landed while
/// the reader was busy are handed over rather than called stale.
pub(crate) struct ReadBudget {
    inner: Pin<Box<dyn Stream<Item = Result<Bytes, BoxError>> + Send>>,
    budget: Duration,
    alarm: Deadline,
    aimed: bool,
}

impl ReadBudget {
    pub(crate) fn new<S>(inner: S, budget: Duration) -> Self
    where
        S: Stream<Item = Result<Bytes, BoxError>> + Send + 'static,
    {
        Self {
            inner: Box::pin(inner),
            budget,
            alarm: Deadline::new(),
            aimed: false,
        }
    }
}

impl Stream for ReadBudget {
    type Item = Result<Bytes, BoxError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        match self.inner.as_mut().poll_next(cx) {
            Poll::Ready(item) => {
                // A chunk moved: the next read gets the whole budget again.
                self.aimed = false;
                return Poll::Ready(item);
            }
            Poll::Pending => {}
        }
        let budget = self.budget;
        if !self.aimed {
            self.aimed = true;
            self.alarm.reset(now() + budget);
        }
        if self.alarm.poll_elapsed(cx) {
            self.aimed = false;
            return Poll::Ready(Some(Err(read_stalled(budget))));
        }
        Poll::Pending
    }

    /// Forwards the wrapped stream's hint.
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

/// An upload's progress, shared between its body and the send awaiting it. The
/// budget of a body all the way out stands as the wait for a response head.
pub(crate) struct WriteProgress {
    budget: Duration,
    started: Instant,
    total: Option<u64>,
    moved: AtomicU64,
    taken: AtomicU64,
    aborted: AtomicBool,
    finished: AtomicBool,
}

impl WriteProgress {
    /// Starts a clock for one send attempt, along with the length the body states,
    /// if it states one.
    pub(crate) fn new(budget: Duration, total: Option<u64>) -> Arc<Self> {
        Arc::new(Self {
            budget,
            started: Instant::now(),
            total,
            moved: AtomicU64::new(0),
            taken: AtomicU64::new(0),
            aborted: AtomicBool::new(false),
            // A body of no bytes is all the way out before the send starts.
            finished: AtomicBool::new(total == Some(0)),
        })
    }

    /// Records that a chunk of `len` bytes moved, and that the body is all the way out
    /// once the chunks add up to the length it states.
    fn mark(&self, len: u64) {
        let moved = self.started.elapsed().as_millis() as u64;
        self.moved.fetch_max(moved, Ordering::Relaxed);
        let taken = self.taken.fetch_add(len, Ordering::Relaxed) + len;
        if self.total.is_some_and(|total| taken >= total) {
            self.finish();
        }
    }

    /// Records that the body has been handed over to its last byte.
    fn finish(&self) {
        self.finished.store(true, Ordering::Release);
    }

    /// The instant one budget past the last chunk that moved.
    fn deadline(&self) -> Instant {
        let moved = Duration::from_millis(self.moved.load(Ordering::Relaxed));
        self.started + moved + self.budget
    }

    /// Whether a whole budget has passed with no chunk moving. The clock is read before
    /// the newest chunk: a chunk that moves in between aims the wait point further out
    /// rather than reading as a stall.
    fn is_stalled(&self) -> bool {
        now() >= self.deadline()
    }

    /// Whether the body has to fail.
    pub(crate) fn is_aborted(&self) -> bool {
        self.aborted.load(Ordering::Acquire)
    }

    fn abort(&self) {
        self.aborted.store(true, Ordering::Release);
    }

    /// The failure a stall reports, named after the phase the budget was in.
    pub(crate) fn stalled(&self) -> BoxError {
        if self.finished.load(Ordering::Acquire) {
            head_stalled(self.budget)
        } else {
            write_stalled(self.budget)
        }
    }

    /// Returns once no chunk has moved for the whole budget, after raising the abort
    /// flag. A wake that finds a newer chunk aims the wait point past that one.
    pub(crate) async fn watch(&self) {
        let mut alarm = Deadline::new();
        alarm.reset(self.deadline());
        loop {
            (&mut alarm).await;
            if self.is_stalled() {
                self.abort();
                return;
            }
            alarm.reset(self.deadline());
        }
    }
}

/// A request body that reports the chunks it hands over and fails once its send is
/// aborted. Dropping the awaiting future does not stop the bytes a dispatcher has
/// already taken: the stream ends the transfer itself.
pub(crate) struct WriteBudget {
    inner: Pin<Box<dyn Stream<Item = Result<Bytes, BoxError>> + Send>>,
    progress: Arc<WriteProgress>,
}

impl WriteBudget {
    pub(crate) fn new<S>(inner: S, progress: Arc<WriteProgress>) -> Self
    where
        S: Stream<Item = Result<Bytes, BoxError>> + Send + 'static,
    {
        Self {
            inner: Box::pin(inner),
            progress,
        }
    }
}

impl Stream for WriteBudget {
    type Item = Result<Bytes, BoxError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.progress.is_aborted() {
            return Poll::Ready(Some(Err(self.progress.stalled())));
        }
        match self.inner.as_mut().poll_next(cx) {
            Poll::Ready(Some(Ok(data))) => {
                self.progress.mark(data.len() as u64);
                Poll::Ready(Some(Ok(data)))
            }
            Poll::Ready(Some(other)) => Poll::Ready(Some(other)),
            Poll::Ready(None) => {
                // The body is all the way out: the budget left over waits for the
                // head it opens.
                self.progress.finish();
                Poll::Ready(None)
            }
            Poll::Pending => Poll::Pending,
        }
    }

    /// Forwards the wrapped stream's hint.
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::StreamExt;
    use std::collections::VecDeque;

    fn chunks(parts: &[&[u8]]) -> Vec<Result<Bytes, BoxError>> {
        parts
            .iter()
            .map(|part| Ok(Bytes::from(part.to_vec())))
            .collect()
    }

    /// A stream that hands over one chunk every `every`, and nothing after them.
    fn paced(
        items: Vec<Result<Bytes, BoxError>>,
        every: Duration,
    ) -> impl Stream<Item = Result<Bytes, BoxError>> {
        futures_util::stream::unfold(items, move |mut items| async move {
            if items.is_empty() {
                return None;
            }
            tokio::time::sleep(every).await;
            Some((items.remove(0), items))
        })
    }

    async fn read_all<S>(stream: S) -> Vec<Result<Bytes, BoxError>>
    where
        S: Stream<Item = Result<Bytes, BoxError>>,
    {
        let mut stream = Box::pin(stream);
        let mut read = Vec::new();
        while let Some(item) = stream.next().await {
            let failed = item.is_err();
            read.push(item);
            if failed {
                break;
            }
        }
        read
    }

    /// The timeout a stalled clock reports, and the phase it names.
    fn assert_stalled(err: &BoxError, phase: &str) {
        let error = err
            .downcast_ref::<TransportError>()
            .expect("a transport failure, not one of the caller's");
        assert_eq!(error.code(), TransportErrorCode::Timeout);
        assert!(
            error.message().contains(phase),
            "{} names no such phase",
            error.message()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn read_budget_passes_a_body_whose_chunks_keep_arriving() {
        let budget = Duration::from_millis(200);
        let stream = ReadBudget::new(paced(chunks(&[b"a", b"b", b"c"]), budget / 4), budget);

        let read = read_all(stream).await;
        assert_eq!(read.len(), 3, "the body ended on its own");
        assert!(read.iter().all(|item| item.is_ok()));
    }

    #[tokio::test(start_paused = true)]
    async fn read_budget_cuts_a_body_that_stops_arriving() {
        let budget = Duration::from_millis(200);
        let stream = ReadBudget::new(
            futures_util::stream::iter(chunks(&[b"a"])).chain(futures_util::stream::pending()),
            budget,
        );

        let read = read_all(stream).await;
        assert_eq!(read.len(), 2, "the chunk, then the stalled read");
        assert_stalled(
            read[1].as_ref().expect_err("the stalled read fails"),
            "no response body chunk arriving",
        );
    }

    /// A reader that spends longer than the budget between two reads is not a
    /// stalled transfer.
    #[tokio::test(start_paused = true)]
    async fn read_budget_ignores_the_time_a_reader_spends_between_reads() {
        let budget = Duration::from_millis(200);
        let mut waiting = VecDeque::from(chunks(&[b"a", b"b"]));
        let mut stream = ReadBudget::new(
            futures_util::stream::poll_fn(move |_cx| match waiting.pop_front() {
                Some(chunk) => Poll::Ready(Some(chunk)),
                None => Poll::Pending,
            }),
            budget,
        );

        assert_eq!(
            stream.next().await.expect("a chunk").expect("no failure"),
            Bytes::from_static(b"a")
        );
        let _ = tokio::time::advance(budget * 3).await;
        assert_eq!(
            stream.next().await.expect("a chunk").expect("no failure"),
            Bytes::from_static(b"b"),
            "a chunk that landed while the reader was busy is handed over"
        );
    }

    /// A deadline left armed by a stretch that ended in data judges nothing.
    #[tokio::test(start_paused = true)]
    async fn read_budget_drops_the_deadline_a_chunk_arrived_under() {
        let budget = Duration::from_millis(200);
        let mut stream = ReadBudget::new(paced(chunks(&[b"a", b"b"]), budget / 2), budget);

        assert_eq!(
            stream.next().await.expect("a chunk").expect("no failure"),
            Bytes::from_static(b"a")
        );
        let _ = tokio::time::advance(budget).await;
        assert_eq!(
            stream.next().await.expect("a chunk").expect("no failure"),
            Bytes::from_static(b"b"),
            "the clock of the first stretch had passed its deadline"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn write_progress_is_stalled_once_the_budget_passes() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, None);

        assert!(!progress.is_stalled());
        let _ = tokio::time::advance(budget / 2).await;
        assert!(!progress.is_stalled(), "half a budget has passed");
        let _ = tokio::time::advance(budget / 2).await;
        assert!(progress.is_stalled(), "the whole budget has passed");

        progress.mark(1);
        assert!(
            !progress.is_stalled(),
            "a chunk moved, restarting the budget"
        );
    }

    /// A chunk that moved after the clock was read is newer than the clock, and reads as
    /// progress rather than as a budget gone by.
    #[tokio::test(start_paused = true)]
    async fn write_progress_is_not_stalled_by_a_chunk_newer_than_the_clock() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, None);

        progress.mark(1);
        let elapsed = progress.started.elapsed().as_millis() as u64;
        progress.moved.store(elapsed + 1, Ordering::Relaxed);

        assert!(
            !progress.is_stalled(),
            "the newest chunk stands after the clock"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn write_progress_watch_raises_the_abort_flag() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, None);

        progress.watch().await;
        assert!(progress.is_aborted());
    }

    /// Chunks that keep arriving push the watch's deadline along with them.
    #[tokio::test(start_paused = true)]
    async fn write_progress_watch_follows_the_chunks_that_keep_moving() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, None);
        let watch = tokio::spawn({
            let progress = progress.clone();
            async move { progress.watch().await }
        });

        for _ in 0..4 {
            let _ = tokio::time::advance(budget / 2).await;
            progress.mark(1);
        }
        assert!(
            !progress.is_aborted(),
            "two budgets have passed, but every half budget saw a chunk"
        );

        let _ = tokio::time::advance(budget).await;
        watch.await.expect("the watch returns");
        assert!(progress.is_aborted(), "the last chunk got its own budget");
    }

    /// An aborted send ends its body with the failure a stalled read reports.
    #[tokio::test(start_paused = true)]
    async fn write_budget_fails_once_aborted() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, None);
        let mut stream = WriteBudget::new(
            futures_util::stream::iter(chunks(&[b"a"])),
            progress.clone(),
        );

        stream.next().await.expect("a chunk").expect("no failure");
        assert!(!progress.is_aborted(), "every window saw a chunk");

        progress.abort();
        let err = stream
            .next()
            .await
            .expect("the abort is reported")
            .expect_err("an aborted body fails");
        assert_stalled(&err, "no request body chunk handed over");
    }

    /// An upload all the way out is no longer a transfer: the budget left over waits
    /// for a head, and the failure says so.
    #[tokio::test(start_paused = true)]
    async fn write_progress_names_the_phase_the_budget_is_measuring() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, None);
        let mut stream = WriteBudget::new(
            futures_util::stream::iter(chunks(&[b"a", b"b"])),
            progress.clone(),
        );

        // A chunk is still to hand over: this is the upload's own stall.
        stream.next().await.expect("a chunk").expect("no failure");
        assert_stalled(&progress.stalled(), "no request body chunk handed over");

        // The body goes out to its last byte: the budget left over waits for a head.
        stream.next().await.expect("a chunk").expect("no failure");
        assert!(
            stream.next().await.is_none(),
            "the body is handed over to its last byte"
        );
        assert_stalled(&progress.stalled(), "before a response head arrived");
    }

    /// A body that states its length is all the way out once the chunks add up to it.
    #[tokio::test(start_paused = true)]
    async fn write_progress_names_the_head_at_the_stated_length() {
        let budget = Duration::from_millis(200);
        let progress = WriteProgress::new(budget, Some(2));
        let mut stream = WriteBudget::new(
            futures_util::stream::iter(chunks(&[b"a", b"b"])),
            progress.clone(),
        );

        stream.next().await.expect("a chunk").expect("no failure");
        assert_stalled(&progress.stalled(), "no request body chunk handed over");

        stream.next().await.expect("a chunk").expect("no failure");
        assert_stalled(&progress.stalled(), "before a response head arrived");
    }
}
