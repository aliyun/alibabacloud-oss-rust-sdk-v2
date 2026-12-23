use std::collections::VecDeque;
use std::io::{self, SeekFrom};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use bytes::{Bytes, BytesMut};
use futures_util::{Stream, future::BoxFuture, stream::BoxStream};
use tokio::io::ReadBuf;

use crate::{BodyStream, types::BoxError};

use super::OpenOptions;
use super::range::{
    Interval, OpenedBody, Source, at_offset, body_error_kind, early_eof, invalid_response,
};

pub(crate) struct Reader<'a> {
    source: Arc<Source<'a>>,
    options: OpenOptions,
    len: Option<u64>,
    position: u64,
    prefetch_at: u64,
    out_of_order_reads: usize,
    prefetch_seek_origin: Option<u64>,
    state: State<'a>,
}

enum State<'a> {
    Stream(StreamBody),
    NeedRange,
    Opening(BoxFuture<'a, io::Result<OpenedBody>>),
    Prefetch(Window<'a>),
    Eof,
    Failed(Arc<io::Error>),
}

struct StreamBody {
    body: BodyStream,
    chunk: Bytes,
    received: u64,
    end: u64,
}

impl StreamBody {
    fn new(body: BodyStream, start: u64, end: u64) -> Self {
        Self {
            body,
            chunk: Bytes::new(),
            received: start,
            end,
        }
    }

    fn chunk_start(&self) -> u64 {
        self.received - self.chunk.len() as u64
    }

    fn has_position(&self, position: u64) -> bool {
        (self.chunk_start()..=self.received).contains(&position)
    }
}

impl<'a> Reader<'a> {
    pub(super) fn new(source: Source<'a>, options: OpenOptions, len: Option<u64>) -> Self {
        Self {
            source: Arc::new(source),
            prefetch_at: options.prefetch_threshold,
            options,
            len,
            position: 0,
            out_of_order_reads: 0,
            prefetch_seek_origin: None,
            state: State::NeedRange,
        }
    }

    pub fn position(&self) -> u64 {
        self.position
    }

    pub fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        let position = match pos {
            SeekFrom::Start(position) => Some(position),
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            SeekFrom::End(delta) => self
                .len
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::Unsupported,
                        "seeking from the end requires the object length",
                    )
                })?
                .checked_add_signed(delta),
        }
        .ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "seek position is out of range")
        })?;
        if position == self.position {
            return Ok(position);
        }
        if matches!(self.state, State::Prefetch(_)) {
            self.prefetch_seek_origin.get_or_insert(self.position);
            self.position = position;
            return Ok(position);
        }
        if !matches!(&self.state, State::Stream(stream) if stream.has_position(position)) {
            self.state = State::NeedRange;
            self.prefetch_at = position.saturating_add(self.options.prefetch_threshold);
        }
        self.position = position;
        Ok(position)
    }

    pub fn poll_read(
        &mut self,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        if self.prefetch_seek_origin.is_some() {
            if self.len.is_some_and(|len| self.position >= len) {
                return Poll::Ready(Ok(()));
            }
            self.apply_prefetch_seek();
        }
        if let State::Failed(error) = &self.state {
            return Poll::Ready(Err(io::Error::new(error.kind(), Arc::clone(error))));
        }
        let result = self.poll_nonempty_read(cx, buf);
        if let Poll::Ready(Err(error)) = result {
            let error = Arc::new(error);
            let result = io::Error::new(error.kind(), Arc::clone(&error));
            self.state = State::Failed(error);
            return Poll::Ready(Err(result));
        }
        result
    }

    fn poll_nonempty_read(
        &mut self,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        for _ in 0..32 {
            match &mut self.state {
                State::Eof => return Poll::Ready(Ok(())),
                State::Failed(_) => unreachable!(),
                State::Opening(request) => {
                    let received = ready!(request.as_mut().poll(cx))?;
                    self.len = Some(received.total);
                    self.state = State::Stream(StreamBody::new(
                        received.body,
                        self.position,
                        received.total,
                    ));
                }
                State::Prefetch(window) => {
                    return window.poll_read(&self.source, cx, &mut self.position, buf);
                }
                State::Stream(_) | State::NeedRange => {
                    if let Some(window) = self.start_prefetch() {
                        self.state = State::Prefetch(window);
                        continue;
                    }
                    let limit = self.prefetch_boundary().unwrap_or(u64::MAX);
                    match &mut self.state {
                        State::Stream(stream) => {
                            if self.position < stream.received {
                                let index = (self.position - stream.chunk_start()) as usize;
                                let count = (stream.chunk.len() - index).min(buf.remaining()).min(
                                    usize::try_from(limit - self.position).unwrap_or(usize::MAX),
                                );
                                buf.put_slice(&stream.chunk[index..index + count]);
                                self.position += count as u64;
                                return Poll::Ready(Ok(()));
                            }
                            match ready!(Pin::new(&mut stream.body).poll_next(cx)) {
                                Some(Ok(chunk)) => {
                                    let received = stream
                                        .received
                                        .checked_add(chunk.len() as u64)
                                        .filter(|end| *end <= stream.end)
                                        .ok_or_else(|| {
                                            invalid_response(
                                                "the object body exceeded its declared length",
                                            )
                                        })?;
                                    if !chunk.is_empty() {
                                        stream.chunk = chunk;
                                        stream.received = received;
                                    }
                                }
                                Some(Err(error)) => self.resume(error)?,
                                None if self.position < stream.end => self.resume(early_eof())?,
                                None => self.state = State::Eof,
                            }
                        }
                        State::NeedRange => {
                            let position = self.position;
                            let len = self.len;
                            if len.is_some_and(|len| position >= len) {
                                return Poll::Ready(Ok(()));
                            }
                            let source = Arc::clone(&self.source);
                            self.state = State::Opening(Box::pin(async move {
                                source.open_at(position, len).await
                            }));
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        cx.waker().wake_by_ref();
        Poll::Pending
    }

    fn resume(&mut self, error: BoxError) -> io::Result<()> {
        if self.len.is_some_and(|len| self.position >= len) {
            return Err(at_offset(
                self.position,
                body_error_kind(error.as_ref()),
                error,
            ));
        }
        self.state = State::NeedRange;
        Ok(())
    }

    fn apply_prefetch_seek(&mut self) {
        let Some(previous) = self.prefetch_seek_origin.take() else {
            return;
        };
        if self.position == previous {
            return;
        }
        self.out_of_order_reads += 1;
        self.state = State::NeedRange;
        self.prefetch_at = self
            .position
            .saturating_add(self.options.prefetch_threshold);
    }

    fn prefetch_len(&self) -> Option<u64> {
        self.len.filter(|_| {
            self.options.enable_prefetch
                && self.out_of_order_reads < self.options.out_of_order_read_threshold
                && self.source.can_read_ranges()
        })
    }

    fn start_prefetch(&self) -> Option<Window<'a>> {
        let len = self.prefetch_len()?;
        let chunk_size = self.options.chunk_size as u64;
        (self.position >= self.prefetch_at && len.saturating_sub(self.position) > chunk_size)
            .then(|| Window::new(self.position, len, chunk_size, self.options.prefetch_num))
    }

    fn prefetch_boundary(&self) -> Option<u64> {
        let len = self.prefetch_len()?;
        (self.position < self.prefetch_at
            && len.saturating_sub(self.prefetch_at) > self.options.chunk_size as u64)
            .then_some(self.prefetch_at)
    }
}

impl tokio::io::AsyncRead for Reader<'_> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.get_mut().poll_read(cx, buf)
    }
}

struct Window<'a> {
    slots: VecDeque<Slot<'a>>,
    next: u64,
    len: u64,
    range_size: u64,
    concurrency: usize,
}

struct Slot<'a> {
    range: Interval,
    bytes: BytesMut,
    state: Segment<'a>,
}

enum Segment<'a> {
    Pending(BoxStream<'a, io::Result<Bytes>>),
    Done(io::Result<()>),
}

impl Slot<'_> {
    fn poll_fill(&mut self, cx: &mut Context<'_>, target: usize) {
        while let Segment::Pending(stream) = &mut self.state {
            if self.bytes.len() >= target && self.bytes.len() < self.range.len() as usize {
                break;
            }
            match stream.as_mut().poll_next(cx) {
                Poll::Pending => break,
                Poll::Ready(Some(Ok(chunk))) => self.bytes.extend_from_slice(&chunk),
                Poll::Ready(Some(Err(error))) => self.state = Segment::Done(Err(error)),
                Poll::Ready(None) => self.state = Segment::Done(Ok(())),
            }
        }
    }
}

impl<'a> Window<'a> {
    fn new(start: u64, len: u64, range_size: u64, concurrency: usize) -> Self {
        Self {
            slots: VecDeque::with_capacity(concurrency),
            next: start,
            len,
            range_size,
            concurrency,
        }
    }

    fn poll_read(
        &mut self,
        source: &Arc<Source<'a>>,
        cx: &mut Context<'_>,
        position: &mut u64,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        loop {
            if self.slots.front().is_some_and(|slot| {
                slot.range.end == *position && matches!(slot.state, Segment::Done(Ok(())))
            }) {
                self.slots.pop_front();
            }
            while self.slots.len() < self.concurrency && self.next < self.len {
                let end = self.next.saturating_add(self.range_size).min(self.len);
                let range = Interval {
                    start: self.next,
                    end,
                };
                self.slots.push_back(Slot {
                    range,
                    bytes: BytesMut::with_capacity(range.len() as usize),
                    state: Segment::Pending(Arc::clone(source).range_chunks(range, self.len)),
                });
                self.next = end;
            }
            for (index, slot) in self.slots.iter_mut().enumerate() {
                let target = if index == 0 {
                    ((*position - slot.range.start) as usize).saturating_add(buf.remaining())
                } else {
                    slot.range.len() as usize
                };
                slot.poll_fill(cx, target);
            }
            let Some(head) = self.slots.front_mut() else {
                return Poll::Ready(Ok(()));
            };
            let offset = (*position - head.range.start) as usize;
            let count = (head.bytes.len() - offset).min(buf.remaining());
            if count > 0 {
                buf.put_slice(&head.bytes[offset..offset + count]);
                *position += count as u64;
                return Poll::Ready(Ok(()));
            }
            match &head.state {
                Segment::Pending(_) => return Poll::Pending,
                Segment::Done(Ok(())) => continue,
                Segment::Done(Err(_)) => {
                    let Some(Slot {
                        state: Segment::Done(Err(error)),
                        ..
                    }) = self.slots.pop_front()
                    else {
                        unreachable!();
                    };
                    return Poll::Ready(Err(error));
                }
            }
        }
    }
}
