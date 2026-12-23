use std::borrow::Cow;
use std::error::Error;
use std::io;
use std::sync::Arc;

use bytes::Bytes;
use futures_util::stream::BoxStream;
use futures_util::{StreamExt, stream};

use crate::client::Client;
use crate::models::GetObjectRequest;
use crate::types::BoxError;
use crate::{BodyStream, Headers, OperationOptions};

use super::ObjectMetadata;

pub(super) struct Source<'a> {
    client: Cow<'a, Client>,
    request: GetObjectRequest,
    options: OperationOptions,
    etag: Option<String>,
    last_modified: Option<String>,
}

#[derive(Clone, Copy)]
pub(super) struct Interval {
    pub start: u64,
    pub end: u64,
}

impl Interval {
    pub fn len(self) -> u64 {
        self.end - self.start
    }
}

pub(super) struct OpenedBody {
    pub body: BodyStream,
    pub total: u64,
}

impl<'a> Source<'a> {
    pub fn new(
        client: Cow<'a, Client>,
        request: GetObjectRequest,
        options: OperationOptions,
        metadata: &ObjectMetadata,
    ) -> Self {
        Self {
            client,
            request,
            options,
            etag: metadata.etag().map(str::to_owned),
            last_modified: metadata.headers().get("Last-Modified").map(str::to_owned),
        }
    }

    pub fn can_read_ranges(&self) -> bool {
        self.etag.is_some() || self.last_modified.is_some()
    }

    pub async fn open_at(&self, start: u64, total: Option<u64>) -> io::Result<OpenedBody> {
        self.range(start, None, total).await
    }

    async fn range(
        &self,
        start: u64,
        end: Option<u64>,
        total: Option<u64>,
    ) -> io::Result<OpenedBody> {
        if !self.can_read_ranges() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "cannot read an object range without an ETag or Last-Modified header",
            ));
        }
        let mut request = self.request.clone();
        request.range = Some(match end {
            Some(end) => format!("bytes={start}-{}", end - 1),
            None => format!("bytes={start}-"),
        });
        request.range_behavior = Some("standard".to_owned());
        let mut result = self
            .client
            .get_object_with_options(&request, self.options.clone())
            .await
            .map_err(|source| at_offset(start, io::ErrorKind::Other, source))?;
        if result.status() != 206 {
            return Err(invalid_response(format!(
                "expected HTTP 206 for the range at byte {start}, received {}",
                result.status()
            )));
        }
        self.check_identity(result.headers(), start)?;
        let (actual, actual_total) = parse_range(result.content_range()).ok_or_else(|| {
            invalid_response(format!(
                "invalid Content-Range at byte {start}: {:?}",
                result.content_range()
            ))
        })?;
        if actual.start != start
            || total.is_some_and(|len| len != actual_total)
            || actual.end != end.unwrap_or(actual_total)
            || content_length(result.headers())?.is_some_and(|len| len != actual.len())
        {
            return Err(invalid_response(format!(
                "unexpected Content-Range or length at byte {start}: {:?}",
                result.content_range()
            )));
        }
        Ok(OpenedBody {
            body: result.take_body(),
            total: actual_total,
        })
    }

    fn check_identity(&self, headers: &Headers, start: u64) -> io::Result<()> {
        let etag_matches = self
            .etag
            .as_deref()
            .is_none_or(|expected| headers.get("ETag") == Some(expected));
        let mtime_matches = self
            .last_modified
            .as_deref()
            .is_none_or(|expected| headers.get("Last-Modified") == Some(expected));
        if !etag_matches || !mtime_matches {
            return Err(invalid_response(format!(
                "object identity changed at byte {start}"
            )));
        }
        Ok(())
    }

    pub fn range_chunks(
        self: Arc<Self>,
        range: Interval,
        total: u64,
    ) -> BoxStream<'a, io::Result<Bytes>> {
        stream::try_unfold(
            (self, range.start, None),
            move |(source, offset, mut body): (Arc<Self>, u64, Option<BodyStream>)| async move {
                loop {
                    tokio::task::consume_budget().await;
                    let stream = match body.as_mut() {
                        Some(stream) => stream,
                        None => body.insert(
                            source
                                .range(offset, Some(range.end), Some(total))
                                .await?
                                .body,
                        ),
                    };
                    match stream.next().await {
                        Some(Ok(chunk)) => {
                            if chunk.len() as u64 > range.end - offset {
                                return Err(invalid_response(format!(
                                    "prefetched range at byte {} exceeded its length",
                                    range.start
                                )));
                            }
                            let next = offset + chunk.len() as u64;
                            return Ok(Some((chunk, (source, next, body))));
                        }
                        None if offset == range.end => return Ok(None),
                        Some(Err(error)) if offset == range.end => {
                            return Err(at_offset(offset, body_error_kind(error.as_ref()), error));
                        }
                        _ => body = None,
                    }
                }
            },
        )
        .boxed()
    }
}

fn parse_range(value: &str) -> Option<(Interval, u64)> {
    let (bounds, total) = value.trim().strip_prefix("bytes ")?.split_once('/')?;
    let (start, last) = bounds.split_once('-')?;
    let start = decimal(start)?;
    let end = decimal(last)?.checked_add(1)?;
    let total = decimal(total)?;
    (start < end && end <= total).then_some((Interval { start, end }, total))
}

fn decimal(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

pub(super) fn content_length(headers: &Headers) -> io::Result<Option<u64>> {
    headers
        .get("Content-Length")
        .map(|v| decimal(v.trim()).ok_or_else(|| invalid_response("invalid Content-Length")))
        .transpose()
}

pub(super) fn body_error_kind(error: &(dyn Error + 'static)) -> io::ErrorKind {
    error
        .downcast_ref::<io::Error>()
        .map_or(io::ErrorKind::Other, io::Error::kind)
}

pub(super) fn early_eof() -> BoxError {
    io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "the object body ended before its declared length",
    )
    .into()
}

pub(super) fn invalid_response(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[derive(Debug)]
struct ReadFailure {
    offset: u64,
    source: BoxError,
}

impl std::fmt::Display for ReadFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "reading the object at byte {}: {}",
            self.offset, self.source
        )
    }
}

impl Error for ReadFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.source.as_ref())
    }
}

pub(super) fn at_offset(offset: u64, kind: io::ErrorKind, source: BoxError) -> io::Error {
    io::Error::new(kind, ReadFailure { offset, source })
}
