use std::borrow::Cow;
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use futures_util::{
    Stream, StreamExt, future::BoxFuture, stream::FuturesUnordered, task::AtomicWaker,
};
use tokio::runtime::Handle;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

use crate::client::Client;
use crate::models::{
    AbortMultipartUploadRequest, CompleteMultipartUpload, CompleteMultipartUploadRequest,
    HeadObjectRequest, InitiateMultipartUploadRequest, ListPartsRequest, Part, PutObjectRequest,
    UploadPartRequest,
};
use crate::paginator::Paginator;
use crate::utils::combine_crc64;
use crate::{OperationOptions, RequestBody, ServiceError};

use super::{CreateOptions, WriteCheckpoint};

pub(super) const MIN_PART_SIZE: usize = 100 * 1024;
pub(super) const MAX_PART_SIZE: u64 = 5 * 1024 * 1024 * 1024;

pub(super) struct Writer<'a> {
    position: u64,
    buffer: Vec<u8>,
    next_part: Option<i32>,
    driver: UploadDriver<'a>,
    flushing: Option<PartUpload<'a>>,
    provisional: Option<UploadedPart>,
    phase: Phase<'a>,
}

struct UploadedPart {
    size: u64,
    etag: Option<String>,
    crc64: Option<u64>,
}

impl UploadedPart {
    fn extend_crc64(&self, prefix: u64) -> Option<u64> {
        Some(combine_crc64(prefix, self.crc64?, self.size))
    }
}

type PartUpload<'a> = BoxFuture<'a, io::Result<(i32, UploadedPart)>>;
type Finish<'a> = BoxFuture<'a, io::Result<()>>;

type QueuedPart = (i32, Bytes);
type UploadError = OnceLock<Arc<io::Error>>;

struct DriverBase<'a> {
    source: Arc<UploadSource<'a>>,
    part_size: usize,
    parallel_num: usize,
    multipart: Multipart,
    initiating: Option<BoxFuture<'a, io::Result<String>>>,
    error: Arc<UploadError>,
}

impl DriverBase<'_> {
    fn poll_initiate(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.multipart.checkpoint.is_some() {
            return Poll::Ready(Ok(()));
        }
        let request = self.initiating.get_or_insert_with(|| {
            let source = Arc::clone(&self.source);
            Box::pin(async move { source.initiate().await })
        });
        let result = ready!(request.as_mut().poll(cx));
        self.initiating = None;
        self.multipart.set_upload_id(result?, self.part_size as u64);
        Poll::Ready(Ok(()))
    }

    fn check_error(&self) -> io::Result<()> {
        self.error
            .get()
            .map_or(Ok(()), |error| Err(shared_error(error)))
    }

    fn record_error(&self, error: io::Error) {
        let _ = self.error.set(Arc::new(error));
    }
}

enum UploadDriver<'a> {
    Foreground(Foreground<'a>),
    Background(Background<'a>),
}

impl<'a> UploadDriver<'a> {
    fn base(&self) -> &DriverBase<'a> {
        match self {
            Self::Foreground(driver) => &driver.base,
            Self::Background(driver) => &driver.base,
        }
    }

    fn base_mut(&mut self) -> &mut DriverBase<'a> {
        match self {
            Self::Foreground(driver) => &mut driver.base,
            Self::Background(driver) => &mut driver.base,
        }
    }

    fn checkpoint(&self) -> Option<WriteCheckpoint> {
        if let Self::Background(Background {
            worker: Some(worker),
            ..
        }) = self
        {
            return worker.progress.checkpoint().clone();
        }
        self.base().multipart.checkpoint.clone()
    }

    fn enqueue(&mut self, cx: &mut Context<'_>, part: QueuedPart) {
        match self {
            Self::Foreground(driver) => {
                driver.pending.push_back(part);
                let _ = self.poll(cx);
            }
            Self::Background(driver) => driver.enqueue(part),
        }
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self {
            Self::Foreground(driver) => {
                if let Err(error) = ready!(driver.poll(cx)) {
                    driver.base.record_error(error);
                    driver.clear();
                }
                Poll::Ready(Ok(()))
            }
            Self::Background(driver) => driver.poll(cx),
        }
    }

    fn poll_parts(&mut self, cx: &mut Context<'_>, limit: usize) -> Poll<io::Result<()>> {
        let polled = self.poll(cx);
        self.base().check_error()?;
        if let Poll::Ready(result) = polled {
            result?;
        }
        match self {
            Self::Foreground(driver) if driver.outstanding() > limit => Poll::Pending,
            Self::Foreground(_) => Poll::Ready(Ok(())),
            Self::Background(driver) => driver.poll_capacity(cx, limit),
        }
    }

    fn cancel(&mut self) {
        match self {
            Self::Foreground(driver) => driver.clear(),
            Self::Background(driver) => {
                if let Some(worker) = &mut driver.worker {
                    worker.cancel();
                }
            }
        }
    }
}

struct Foreground<'a> {
    base: DriverBase<'a>,
    pending: VecDeque<QueuedPart>,
    uploading: FuturesUnordered<PartUpload<'a>>,
}

impl Foreground<'_> {
    fn outstanding(&self) -> usize {
        self.pending.len() + self.uploading.len()
    }

    fn clear(&mut self) {
        self.pending.clear();
        self.uploading.clear();
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.outstanding() == 0 {
            return Poll::Ready(Ok(()));
        }
        ready!(self.base.poll_initiate(cx))?;
        loop {
            let upload_id = self.base.multipart.upload_id()?;
            while self.uploading.len() < self.base.parallel_num {
                let Some(part) = self.pending.pop_front() else {
                    break;
                };
                self.uploading
                    .push(part_upload(&self.base.source, upload_id.to_owned(), part));
            }
            let Some(result) = ready!(Pin::new(&mut self.uploading).poll_next(cx)) else {
                return Poll::Ready(Ok(()));
            };
            let (number, part) = result?;
            self.base.multipart.confirm_part(number, part)?;
        }
    }
}

struct Background<'a> {
    base: DriverBase<'a>,
    runtime: Handle,
    worker: Option<BackgroundWorker>,
}

impl<'a> Background<'a> {
    fn new(base: DriverBase<'a>) -> io::Result<Self> {
        let runtime = Handle::try_current().map_err(|_| {
            io::Error::other("background multipart uploads require a Tokio runtime")
        })?;
        Ok(Self {
            base,
            runtime,
            worker: None,
        })
    }

    fn enqueue(&mut self, part: QueuedPart) {
        let base = &mut self.base;
        let worker = self.worker.get_or_insert_with(|| {
            let source = Arc::new(UploadSource {
                client: Cow::Owned(base.source.client.as_ref().clone()),
                bucket: base.source.bucket.clone(),
                key: base.source.key.clone(),
                template: base.source.template.clone(),
                options: base.source.options.clone(),
            });
            let multipart = std::mem::take(&mut base.multipart);
            let progress = Arc::new(BackgroundProgress {
                checkpoint: Mutex::new(multipart.checkpoint.clone()),
                outstanding: AtomicUsize::new(0),
                writer: AtomicWaker::new(),
                error: Arc::clone(&base.error),
            });
            let (pending, receiver) = mpsc::channel(base.parallel_num + 1);
            let (cancel, cancelled) = oneshot::channel();
            let task = self.runtime.spawn(multipart.run_background(
                source,
                base.part_size as u64,
                base.parallel_num,
                receiver,
                cancelled,
                Arc::clone(&progress),
            ));
            BackgroundWorker {
                pending,
                cancel: Some(cancel),
                task: Some(task),
                progress,
            }
        });
        worker.progress.outstanding.fetch_add(1, Ordering::AcqRel);
        if let Err(error) = worker.pending.try_send(part) {
            worker.progress.outstanding.fetch_sub(1, Ordering::AcqRel);
            base.record_error(io::Error::new(
                io::ErrorKind::BrokenPipe,
                format!("failed to enqueue multipart upload part: {error}"),
            ));
        }
    }

    fn poll(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let Some(worker) = &mut self.worker else {
            return Poll::Ready(Ok(()));
        };
        if let Some(task) = &mut worker.task {
            let result = ready!(Pin::new(task).poll(cx));
            worker.task = None;
            self.base.multipart = result.map_err(io::Error::other)?;
        }
        Poll::Ready(Ok(()))
    }

    fn poll_capacity(&self, cx: &mut Context<'_>, limit: usize) -> Poll<io::Result<()>> {
        let Some(worker) = &self.worker else {
            return Poll::Ready(Ok(()));
        };
        let progress = &worker.progress;
        if progress.outstanding.load(Ordering::Acquire) <= limit {
            return Poll::Ready(Ok(()));
        }
        progress.writer.register(cx.waker());
        self.base.check_error()?;
        if progress.outstanding.load(Ordering::Acquire) <= limit {
            Poll::Ready(Ok(()))
        } else {
            Poll::Pending
        }
    }
}

struct BackgroundWorker {
    pending: mpsc::Sender<QueuedPart>,
    cancel: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<Multipart>>,
    progress: Arc<BackgroundProgress>,
}

impl BackgroundWorker {
    fn cancel(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            let _ = cancel.send(());
        }
    }
}

impl Drop for BackgroundWorker {
    fn drop(&mut self) {
        self.cancel();
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

struct BackgroundProgress {
    checkpoint: Mutex<Option<WriteCheckpoint>>,
    outstanding: AtomicUsize,
    writer: AtomicWaker,
    error: Arc<UploadError>,
}

impl BackgroundProgress {
    fn checkpoint(&self) -> std::sync::MutexGuard<'_, Option<WriteCheckpoint>> {
        // The mutex only protects replacing a complete snapshot.
        self.checkpoint
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

enum Phase<'a> {
    Open,
    Finishing,
    Committing(Finish<'a>),
    Committed,
    Cancelling,
    Aborting(Finish<'a>),
    Aborted,
    Failed(Arc<io::Error>),
    CommitFailed(Arc<io::Error>),
    AbortFailed(Arc<io::Error>),
}

impl<'a> Writer<'a> {
    pub(super) fn new(
        client: Cow<'a, Client>,
        bucket: &str,
        key: &str,
        options: &CreateOptions,
    ) -> io::Result<Self> {
        let base = DriverBase {
            source: Arc::new(UploadSource {
                client,
                bucket: bucket.to_owned(),
                key: key.to_owned(),
                template: options.create_parameter.clone().unwrap_or_default(),
                options: options.operation_options.clone(),
            }),
            part_size: options.part_size,
            parallel_num: options.parallel_num,
            multipart: Multipart::default(),
            initiating: None,
            error: Arc::new(UploadError::new()),
        };
        let driver = if options.background_io {
            UploadDriver::Background(Background::new(base)?)
        } else {
            UploadDriver::Foreground(Foreground {
                base,
                pending: VecDeque::new(),
                uploading: FuturesUnordered::new(),
            })
        };
        Ok(Self {
            position: 0,
            buffer: Vec::new(),
            next_part: Some(1),
            driver,
            flushing: None,
            provisional: None,
            phase: Phase::Open,
        })
    }

    pub(super) fn position(&self) -> u64 {
        self.position
    }

    pub(super) fn checkpoint(&self) -> Option<WriteCheckpoint> {
        self.driver.checkpoint()
    }

    fn last_error(&self) -> Option<&Arc<io::Error>> {
        match &self.phase {
            Phase::Failed(error) | Phase::CommitFailed(error) | Phase::AbortFailed(error) => {
                Some(error)
            }
            _ => None,
        }
    }

    pub(super) async fn restore(
        &mut self,
        checkpoint: &WriteCheckpoint,
    ) -> Result<(), crate::BoxError> {
        let base = self.driver.base_mut();
        let (parts, crc64) = base.source.load_uploaded_parts(checkpoint).await?;
        self.position = checkpoint.offset;
        self.next_part = next_part_number(parts.len());
        base.multipart = Multipart {
            parts,
            checkpoint: Some(WriteCheckpoint {
                crc64,
                ..checkpoint.clone()
            }),
        };
        Ok(())
    }

    pub(super) fn poll_write(
        &mut self,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.check_open()?;
        let is_empty = buf.is_empty();
        let ready_to_write = self.poll_prepare_write(cx, is_empty);
        ready!(self.check_write_result(ready_to_write))?;
        if is_empty {
            return Poll::Ready(Ok(0));
        }

        let part_size = self.driver.base().part_size;
        let count = buf.len().min(part_size - self.buffer.len());
        let needed = self.buffer.len() + count;
        if needed > self.buffer.capacity() {
            let target = needed
                .max(self.buffer.capacity().saturating_mul(2))
                .min(part_size);
            self.buffer
                .try_reserve_exact(target - self.buffer.len())
                .map_err(io::Error::other)?;
        }
        self.buffer.extend_from_slice(&buf[..count]);
        self.position += count as u64;
        if self.buffer.len() == part_size {
            self.enqueue_part(cx);
        }
        Poll::Ready(Ok(count))
    }

    fn poll_prepare_write(&mut self, cx: &mut Context<'_>, is_empty: bool) -> Poll<io::Result<()>> {
        if is_empty {
            return self.driver.poll_parts(cx, usize::MAX);
        }
        ready!(self.driver.poll_parts(cx, self.driver.base().parallel_num))?;
        self.poll_tail(cx)
    }

    pub(super) fn poll_flush(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if matches!(self.phase, Phase::Committed) {
            return Poll::Ready(Ok(()));
        }
        self.check_open()?;
        let result = self.poll_flush_inner(cx);
        self.check_write_result(result)
    }

    fn poll_flush_inner(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        ready!(self.driver.poll_parts(cx, 0))?;
        ready!(self.poll_tail(cx))?;
        if self.buffer.is_empty() || self.provisional_is_current() {
            return Poll::Ready(Ok(()));
        }
        let number = self.next_part.ok_or_else(part_number_exhausted)?;
        let upload_id = match self.upload_id() {
            Some(upload_id) => upload_id,
            None => {
                let base = self.driver.base_mut();
                ready!(base.poll_initiate(cx))?;
                base.multipart.upload_id()?.to_owned()
            }
        };
        let body = Bytes::copy_from_slice(&self.buffer);
        self.flushing = Some(part_upload(
            &self.driver.base().source,
            upload_id,
            (number, body),
        ));
        self.poll_tail(cx)
    }

    pub(super) fn poll_shutdown(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        loop {
            match &mut self.phase {
                Phase::Open => {
                    if self.position == 0 && self.upload_id().is_some() {
                        return Poll::Ready(Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "write data before committing a resumed upload with no confirmed parts",
                        )));
                    }
                    self.phase = Phase::Finishing;
                }
                Phase::Finishing => {
                    let commit = ready!(self.poll_finish(cx)).map_err(|error| self.fail(error))?;
                    self.phase = Phase::Committing(commit);
                }
                Phase::Committing(commit) => {
                    let result = ready!(commit.as_mut().poll(cx));
                    return Poll::Ready(match result {
                        Ok(()) => {
                            self.phase = Phase::Committed;
                            Ok(())
                        }
                        Err(error) => Err(Self::save_error(error, |error| {
                            self.phase = Phase::CommitFailed(error)
                        })),
                    });
                }
                Phase::Committed => return Poll::Ready(Ok(())),
                _ => return Poll::Ready(self.check_open()),
            }
        }
    }

    fn poll_finish(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<Finish<'a>>> {
        ready!(self.driver.poll_parts(cx, self.driver.base().parallel_num))?;
        let base = self.driver.base();
        if self.next_part == Some(1) && base.initiating.is_none() && self.upload_id().is_none() {
            let source = Arc::clone(&base.source);
            let body = Bytes::from(std::mem::take(&mut self.buffer));
            return Poll::Ready(Ok(Box::pin(async move { source.put_single(body).await })));
        }
        ready!(self.poll_tail(cx))?;
        if !self.buffer.is_empty() && !self.provisional_is_current() {
            self.enqueue_part(cx);
        }
        ready!(self.driver.poll_parts(cx, 0))?;
        self.driver.cancel();
        ready!(self.driver.poll(cx))?;
        let base = self.driver.base_mut();
        if let Some(part) = self.provisional.take() {
            let number = self.next_part.ok_or_else(part_number_exhausted)?;
            base.multipart.parts.insert(number, part);
            self.buffer = Vec::new();
        }
        let source = Arc::clone(&base.source);
        let upload_id = base.multipart.upload_id()?.to_owned();
        let parts = std::mem::take(&mut base.multipart.parts);
        let size = self.position;
        Poll::Ready(Ok(Box::pin(async move {
            source.complete(upload_id, parts, size).await
        })))
    }

    pub(super) fn poll_abort(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        loop {
            match &mut self.phase {
                Phase::Committed | Phase::Aborted => return Poll::Ready(Ok(())),
                Phase::Committing(_) => {
                    return Poll::Ready(Err(io::Error::other("the commit is still in progress")));
                }
                Phase::AbortFailed(error) => return Poll::Ready(Err(shared_error(error))),
                Phase::Cancelling => {
                    // Wait for initiation that may already have reached OSS before aborting.
                    let joined = ready!(self.driver.poll(cx));
                    let base = self.driver.base_mut();
                    let initiated = if base.initiating.is_some() {
                        ready!(base.poll_initiate(cx))
                    } else {
                        joined
                    };
                    base.multipart.parts.clear();
                    let Some(upload_id) = self.upload_id() else {
                        let result = self.driver.base().check_error().and(initiated);
                        return Poll::Ready(self.finish_abort(result));
                    };
                    let source = Arc::clone(&self.driver.base().source);
                    self.phase =
                        Phase::Aborting(Box::pin(async move { source.abort(upload_id).await }));
                }
                Phase::Aborting(abort) => {
                    let result = ready!(abort.as_mut().poll(cx));
                    return Poll::Ready(self.finish_abort(result));
                }
                _ => {
                    if let Phase::CommitFailed(error) = &self.phase {
                        if self.upload_id().is_none() {
                            return Poll::Ready(Err(shared_error(error)));
                        }
                    }
                    self.discard_buffers();
                    self.driver.cancel();
                    self.phase = Phase::Cancelling;
                }
            }
        }
    }

    fn finish_abort(&mut self, result: io::Result<()>) -> io::Result<()> {
        match result {
            Ok(()) => {
                self.phase = Phase::Aborted;
                Ok(())
            }
            Err(error) => Err(Self::save_error(error, |error| {
                self.phase = Phase::AbortFailed(error)
            })),
        }
    }

    fn check_open(&self) -> io::Result<()> {
        if matches!(self.phase, Phase::Open) {
            Ok(())
        } else if let Some(error) = self.last_error() {
            Err(shared_error(error))
        } else {
            Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "the writer is closing or closed",
            ))
        }
    }

    fn discard_buffers(&mut self) {
        self.flushing = None;
        self.provisional = None;
        self.buffer = Vec::new();
    }

    fn save_error(error: io::Error, set: impl FnOnce(Arc<io::Error>)) -> io::Error {
        let error = Arc::new(error);
        let returned = shared_error(&error);
        set(error);
        returned
    }

    fn fail(&mut self, error: io::Error) -> io::Error {
        self.discard_buffers();
        self.driver.cancel();
        Self::save_error(error, |error| self.phase = Phase::Failed(error))
    }

    fn check_write_result(&mut self, result: Poll<io::Result<()>>) -> Poll<io::Result<()>> {
        result.map(|result| result.map_err(|error| self.fail(error)))
    }

    fn upload_id(&self) -> Option<String> {
        self.checkpoint().map(|checkpoint| checkpoint.upload_id)
    }

    fn enqueue_part(&mut self, cx: &mut Context<'_>) {
        let body = Bytes::from(std::mem::take(&mut self.buffer));
        self.provisional = None;
        let base = self.driver.base();
        if base.error.get().is_some() {
            return;
        }
        let Some(number) = self.next_part else {
            base.record_error(part_number_exhausted());
            return;
        };
        self.next_part = number.checked_add(1);
        self.driver.enqueue(cx, (number, body));
    }

    fn poll_tail(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let base = self.driver.base_mut();
        if base.initiating.is_some() {
            ready!(base.poll_initiate(cx))?;
        }
        if let Some(part) = &mut self.flushing {
            let result = ready!(part.as_mut().poll(cx));
            self.flushing = None;
            let (_, part) = result?;
            self.provisional = Some(part);
        }
        Poll::Ready(Ok(()))
    }

    fn provisional_is_current(&self) -> bool {
        self.provisional
            .as_ref()
            .is_some_and(|part| part.size == self.buffer.len() as u64)
    }
}

#[derive(Default)]
struct Multipart {
    checkpoint: Option<WriteCheckpoint>,
    parts: BTreeMap<i32, UploadedPart>,
}

impl Multipart {
    fn set_upload_id(&mut self, upload_id: String, part_size: u64) {
        self.checkpoint = Some(WriteCheckpoint {
            upload_id,
            part_size,
            offset: 0,
            crc64: Some(0),
        });
    }

    fn upload_id(&self) -> io::Result<&str> {
        self.checkpoint
            .as_ref()
            .map(|checkpoint| checkpoint.upload_id.as_str())
            .ok_or_else(missing_upload_id)
    }

    fn confirm_part(&mut self, number: i32, part: UploadedPart) -> io::Result<bool> {
        let checkpoint = self.checkpoint.as_mut().ok_or_else(missing_upload_id)?;
        self.parts.insert(number, part);
        if number as u64 != checkpoint.offset / checkpoint.part_size + 1 {
            return Ok(false);
        }
        let offset = checkpoint.offset;
        for next in number..=i32::MAX {
            let Some(part) = self
                .parts
                .get(&next)
                .filter(|part| part.size == checkpoint.part_size)
            else {
                break;
            };
            checkpoint.offset += checkpoint.part_size;
            checkpoint.crc64 = checkpoint.crc64.and_then(|crc| part.extend_crc64(crc));
        }
        Ok(checkpoint.offset != offset)
    }

    async fn run_background(
        mut self,
        source: Arc<UploadSource<'static>>,
        part_size: u64,
        parallel: usize,
        mut pending: mpsc::Receiver<QueuedPart>,
        mut cancel: oneshot::Receiver<()>,
        progress: Arc<BackgroundProgress>,
    ) -> Self {
        let result: io::Result<()> = async {
            let first = tokio::select! {
                biased;
                _ = &mut cancel => return Ok(()),
                part = pending.recv() => part,
            };
            let Some((number, body)) = first else {
                return Ok(());
            };
            let upload_id = if let Some(checkpoint) = &self.checkpoint {
                checkpoint.upload_id.clone()
            } else {
                // Once initiation starts, obtain its upload ID even if abort is requested.
                let upload_id = source.initiate().await?;
                self.set_upload_id(upload_id.clone(), part_size);
                *progress.checkpoint() = self.checkpoint.clone();
                upload_id
            };
            let mut uploading = FuturesUnordered::new();
            uploading.push(source.upload_part(upload_id.clone(), number, body));
            loop {
                tokio::select! {
                    biased;
                    _ = &mut cancel => return Ok(()),
                    Some(result) = uploading.next() => {
                        let (number, part) = result?;
                        if self.confirm_part(number, part)? {
                            *progress.checkpoint() = self.checkpoint.clone();
                        }
                        progress.outstanding.fetch_sub(1, Ordering::AcqRel);
                        progress.writer.wake();
                    }
                    part = pending.recv(), if uploading.len() < parallel => {
                        let Some((number, body)) = part else { return Ok(()); };
                        uploading.push(source.upload_part(upload_id.clone(), number, body));
                    }
                }
            }
        }
        .await;
        if let Err(error) = result {
            let _ = progress.error.set(Arc::new(error));
        }
        progress.writer.wake();
        self
    }
}

fn part_upload<'a>(
    source: &Arc<UploadSource<'a>>,
    upload_id: String,
    (number, body): QueuedPart,
) -> PartUpload<'a> {
    let source = Arc::clone(source);
    Box::pin(async move { source.upload_part(upload_id, number, body).await })
}

fn next_part_number(confirmed_parts: usize) -> Option<i32> {
    i32::try_from(confirmed_parts).ok()?.checked_add(1)
}

fn part_number_exhausted() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "multipart part number exceeds the range of the request field",
    )
}

fn missing_upload_id() -> io::Error {
    io::Error::other("multipart upload has no upload ID")
}

fn shared_error(error: &Arc<io::Error>) -> io::Error {
    io::Error::new(error.kind(), Arc::clone(error))
}

pub(super) fn invalid_checkpoint(reason: impl std::fmt::Display) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("invalid write checkpoint: {reason}"),
    )
}

struct UploadSource<'a> {
    client: Cow<'a, Client>,
    bucket: String,
    key: String,
    template: PutObjectRequest,
    options: OperationOptions,
}

impl UploadSource<'_> {
    async fn put_single(&self, body: Bytes) -> io::Result<()> {
        let request = self
            .template
            .clone()
            .with_bucket(self.bucket.as_str())
            .with_key(self.key.as_str())
            .with_body(RequestBody::from_bytes(body));
        self.client
            .put_object_with_options(&request, self.options.clone())
            .await
            .map_err(io::Error::other)?;
        Ok(())
    }

    async fn initiate(&self) -> io::Result<String> {
        let request = self.initiate_request();
        let output = self
            .client
            .initiate_multipart_upload_with_options(&request, self.options.clone())
            .await
            .map_err(io::Error::other)?;
        if output.upload_id().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "multipart response did not contain an upload ID",
            ));
        }
        Ok(output.upload_id().to_owned())
    }

    async fn upload_part(
        &self,
        upload_id: String,
        number: i32,
        body: Bytes,
    ) -> io::Result<(i32, UploadedPart)> {
        let size = body.len() as u64;
        let mut request = UploadPartRequest::default()
            .with_bucket(self.bucket.as_str())
            .with_key(self.key.as_str())
            .with_upload_id(upload_id)
            .with_part_number(number)
            .with_body(RequestBody::from_bytes(body));
        request.common.clone_from(&self.template.common);
        let output = self
            .client
            .upload_part_with_options(&request, self.options.clone())
            .await
            .map_err(io::Error::other)?;
        Ok((
            number,
            UploadedPart {
                size,
                etag: output.headers().get("ETag").map(str::to_owned),
                crc64: output.hash_crc64().parse().ok(),
            },
        ))
    }

    async fn load_uploaded_parts(
        &self,
        checkpoint: &WriteCheckpoint,
    ) -> Result<(BTreeMap<i32, UploadedPart>, Option<u64>), crate::BoxError> {
        let mut request = ListPartsRequest::default()
            .with_bucket(self.bucket.as_str())
            .with_key(self.key.as_str())
            .with_upload_id(checkpoint.upload_id.as_str());
        request.common.clone_from(&self.template.common);
        let mut paginator = self
            .client
            .paginator_with_options(request, self.options.clone());
        let expected_size = Some(checkpoint.part_size as i64);
        let mut confirmed_offset = 0;
        let mut confirmed_parts = BTreeMap::new();
        while paginator.has_next() {
            let page = paginator.next_page().await?;
            for part in page.parts() {
                if confirmed_offset == checkpoint.offset {
                    break;
                }
                let number = next_part_number(confirmed_parts.len())
                    .ok_or_else(|| invalid_checkpoint(part_number_exhausted()))?;
                if part.part_number != Some(number) {
                    return Err(
                        invalid_checkpoint(format_args!("expected part number {number}")).into(),
                    );
                }
                if part.size != expected_size {
                    return Err(invalid_checkpoint(format_args!(
                        "part {number} size does not match checkpoint"
                    ))
                    .into());
                }
                confirmed_parts.insert(
                    number,
                    UploadedPart {
                        size: checkpoint.part_size,
                        etag: part.etag.clone(),
                        crc64: part.hash_crc64.as_deref().and_then(|crc| crc.parse().ok()),
                    },
                );
                confirmed_offset += checkpoint.part_size;
            }
            if confirmed_offset == checkpoint.offset {
                break;
            }
        }
        if confirmed_offset != checkpoint.offset {
            return Err(invalid_checkpoint("one or more confirmed parts are missing").into());
        }
        let crc64 = confirmed_parts
            .values()
            .try_fold(0, |crc, part| part.extend_crc64(crc));
        if checkpoint.crc64.is_some() && crc64 != checkpoint.crc64 {
            return Err(
                invalid_checkpoint("confirmed prefix CRC64 is missing or does not match").into(),
            );
        }
        Ok((confirmed_parts, crc64))
    }

    async fn complete(
        &self,
        upload_id: String,
        mut parts: BTreeMap<i32, UploadedPart>,
        size: u64,
    ) -> io::Result<()> {
        let manifest = parts
            .iter_mut()
            .map(|(&number, part)| Part {
                part_number: Some(number),
                etag: part.etag.take(),
                ..Default::default()
            })
            .collect();
        let mut request = CompleteMultipartUploadRequest::default()
            .with_bucket(self.bucket.as_str())
            .with_key(self.key.as_str())
            .with_upload_id(upload_id)
            .with_complete_multipart_upload(CompleteMultipartUpload { parts: manifest });
        request
            .forbid_overwrite
            .clone_from(&self.template.forbid_overwrite);
        request.object_acl.clone_from(&self.template.object_acl);
        request.common.clone_from(&self.template.common);
        let error = match self
            .client
            .complete_multipart_upload_with_options(&request, self.options.clone())
            .await
        {
            Ok(_) => return Ok(()),
            Err(error) => error,
        };
        // A successful Complete can consume the upload ID before the client sees its response.
        if !error
            .downcast_ref::<ServiceError>()
            .is_some_and(|err| err.error_code() == "NoSuchUpload")
        {
            return Err(io::Error::other(error));
        }
        let Some(crc64) = parts
            .values()
            .try_fold(0, |crc, part| part.extend_crc64(crc))
        else {
            return Err(io::Error::other(error));
        };
        let mut head = HeadObjectRequest::default()
            .with_bucket(self.bucket.as_str())
            .with_key(self.key.as_str());
        head.common.clone_from(&self.template.common);
        if self
            .client
            .head_object_with_options(&head, self.options.clone())
            .await
            .is_ok_and(|object| {
                u64::try_from(object.content_length()).ok() == Some(size)
                    && object.hash_crc64().parse().ok() == Some(crc64)
            })
        {
            return Ok(());
        }
        Err(io::Error::other(error))
    }

    async fn abort(&self, upload_id: String) -> io::Result<()> {
        let mut request = AbortMultipartUploadRequest::default()
            .with_bucket(self.bucket.as_str())
            .with_key(self.key.as_str())
            .with_upload_id(upload_id);
        request.common.clone_from(&self.template.common);
        self.client
            .abort_multipart_upload_with_options(&request, self.options.clone())
            .await
            .map_err(io::Error::other)?;
        Ok(())
    }

    fn initiate_request(&self) -> InitiateMultipartUploadRequest {
        let template = &self.template;
        let mut request = InitiateMultipartUploadRequest {
            bucket: Some(self.bucket.clone()),
            key: Some(self.key.clone()),
            cache_control: template.cache_control.clone(),
            content_disposition: template.content_disposition.clone(),
            content_encoding: template.content_encoding.clone(),
            expires: template.expires.clone(),
            forbid_overwrite: template.forbid_overwrite.clone(),
            server_side_encryption: template.server_side_encryption.clone(),
            server_side_data_encryption: template.server_side_data_encryption.clone(),
            server_side_encryption_key_id: template.server_side_encryption_key_id.clone(),
            tagging: template.tagging.clone(),
            storage_class: template.storage_class.clone(),
            metadata: template.metadata.clone(),
            common: template.common.clone(),
            ..Default::default()
        };
        if let Some(content_type) = &template.content_type {
            request.set_header("Content-Type", content_type);
        }
        request
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn confirming_the_last_representable_part_advances_the_checkpoint() {
        let size = MIN_PART_SIZE as u64;
        let confirmed_parts = i32::MAX as usize - 1;
        let mut multipart = Multipart {
            checkpoint: Some(WriteCheckpoint {
                upload_id: "upload".into(),
                part_size: size,
                offset: confirmed_parts as u64 * size,
                crc64: None,
            }),
            ..Multipart::default()
        };
        let number = next_part_number(confirmed_parts).unwrap();
        assert_eq!(number, i32::MAX);
        assert!(
            multipart
                .confirm_part(
                    number,
                    UploadedPart {
                        size,
                        etag: None,
                        crc64: None,
                    },
                )
                .unwrap()
        );
        assert_eq!(multipart.checkpoint.unwrap().offset, i32::MAX as u64 * size);
        assert_eq!(next_part_number(i32::MAX as usize), None);
    }
}
