use std::borrow::Cow;
use std::future::poll_fn;
use std::io;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use bytes::Bytes;
use futures_util::future::BoxFuture;

use crate::client::Client;
use crate::models::{AppendObjectRequest, HeadObjectRequest};
use crate::types::BoxError;
use crate::utils::{is_valid_bucket_name, is_valid_object_name};
use crate::{ByteContent, RequestBody, ServiceError, TransportError, TransportErrorCode};

use super::range::invalid_response;
use super::{AppendOptions, ObjectMetadata};

const REQUEST_PAYER: &str = "x-oss-request-payer";

pub(super) struct Appender<'a> {
    source: Arc<AppendSource<'a>>,
    remote: Option<RemoteEnd>,
    state: State<'a>,
}

enum State<'a> {
    Open,
    Appending(BoxFuture<'a, io::Result<RemoteEnd>>),
    Failed,
    Closed,
}

struct AppendSource<'a> {
    client: Cow<'a, Client>,
    bucket: String,
    key: String,
    request_payer: Option<String>,
    options: AppendOptions,
}

#[derive(Clone, Copy)]
struct RemoteEnd {
    position: u64,
    crc64: Option<u64>,
}

impl<'a> Appender<'a> {
    pub(super) async fn open(
        client: Cow<'a, Client>,
        bucket: &str,
        key: &str,
        options: &AppendOptions,
    ) -> io::Result<(ObjectMetadata, Self)> {
        if !is_valid_bucket_name(bucket) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "input.bucket is invalid",
            ));
        }
        if !is_valid_object_name(key) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "input.key is invalid",
            ));
        }
        let request_payer = options.create_parameter.as_ref().and_then(|request| {
            request
                .get_headers()
                .iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(REQUEST_PAYER))
                .map(|(_, value)| value.clone())
        });
        let source = AppendSource {
            client,
            bucket: bucket.to_owned(),
            key: key.to_owned(),
            request_payer,
            options: options.clone(),
        };
        let (remote, metadata) = match source.head().await? {
            Some((remote, metadata)) => (Some(remote), metadata),
            None => (None, ObjectMetadata::default()),
        };
        Ok((
            metadata,
            Self {
                source: Arc::new(source),
                remote,
                state: State::Open,
            },
        ))
    }

    pub(super) fn position(&self) -> u64 {
        self.remote.map_or(0, |end| end.position)
    }

    pub(super) async fn write_bytes(&mut self, data: &[u8]) -> io::Result<usize> {
        if !self.source.options.direct {
            return poll_fn(|cx| self.poll_write(cx, data)).await;
        }
        let body = RequestBody::from_bytes(Bytes::copy_from_slice(data));
        self.write_direct(body).await
    }

    pub(super) async fn write_stream(
        &mut self,
        content: Arc<dyn ByteContent>,
    ) -> io::Result<usize> {
        if !self.source.options.direct {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "write_stream requires direct append mode",
            ));
        }
        self.write_direct(content).await
    }

    async fn write_direct(&mut self, body: Arc<dyn ByteContent>) -> io::Result<usize> {
        if body.content_length() == Some(0) {
            return Ok(0);
        }
        let start = self.position();
        let remote = self.source.append(self.remote, body).await?;
        self.remote = Some(remote);
        let written = remote.position - start;
        usize::try_from(written).map_err(|_| {
            io::Error::other(format!(
                "append succeeded, but the written byte count ({written}) exceeds usize::MAX"
            ))
        })
    }

    pub(super) fn poll_write(
        &mut self,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        if matches!(self.state, State::Closed) {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::BrokenPipe,
                "append writer is closed",
            )));
        }
        ready!(self.poll_flush(cx))?;
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let len = buf.len();
        append_end(self.position(), len as u64)?;
        let body = RequestBody::from_bytes(Bytes::copy_from_slice(buf));
        let source = self.source.clone();
        let remote = self.remote;
        self.state = State::Appending(Box::pin(async move { source.append(remote, body).await }));
        // Once this input has been accepted, a pending response must not make the caller retry it.
        if let Poll::Ready(result) = self.poll_flush(cx) {
            result?;
        }
        Poll::Ready(Ok(len))
    }

    pub(super) fn poll_flush(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if self.source.options.direct {
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "AsyncWrite is not supported in direct append mode",
            )));
        }
        let result = match &mut self.state {
            State::Open | State::Closed => return Poll::Ready(Ok(())),
            State::Failed => return Poll::Ready(Err(append_failed())),
            State::Appending(append) => ready!(append.as_mut().poll(cx)),
        };
        Poll::Ready(self.finish_append(result))
    }

    fn finish_append(&mut self, result: io::Result<RemoteEnd>) -> io::Result<()> {
        match result {
            Ok(remote) => {
                self.remote = Some(remote);
                self.state = State::Open;
                Ok(())
            }
            Err(err) => {
                self.state = State::Failed;
                Err(err)
            }
        }
    }

    pub(super) fn poll_shutdown(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        ready!(self.poll_flush(cx))?;
        self.state = State::Closed;
        Poll::Ready(Ok(()))
    }
}

impl AppendSource<'_> {
    async fn head(&self) -> io::Result<Option<(RemoteEnd, ObjectMetadata)>> {
        let mut request = HeadObjectRequest::default()
            .with_bucket(&self.bucket)
            .with_key(&self.key);
        request.set_header("Accept-Encoding", "identity");
        if let Some(payer) = self.request_payer.as_deref() {
            request.set_header(REQUEST_PAYER, payer);
        }
        let result = match self
            .client
            .head_object_with_options(&request, self.options.operation_options.clone())
            .await
        {
            Ok(result) => result,
            Err(err)
                if err
                    .downcast_ref::<ServiceError>()
                    .is_some_and(|err| err.status_code() == 404) =>
            {
                return Ok(None);
            }
            Err(err) => return Err(into_io_error(err)),
        };
        if !result.object_type().eq_ignore_ascii_case("Appendable") {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "object is not appendable",
            ));
        }
        let position = result.next_append_position().ok_or_else(|| {
            invalid_response("missing or invalid next append position in HEAD response")
        })?;
        Ok(Some((
            RemoteEnd {
                position: position as u64,
                crc64: result.hash_crc64().parse().ok(),
            },
            ObjectMetadata {
                len: u64::try_from(result.content_length()).ok(),
                headers: result.headers,
            },
        )))
    }

    async fn append(
        &self,
        remote: Option<RemoteEnd>,
        body: Arc<dyn ByteContent>,
    ) -> io::Result<RemoteEnd> {
        let start = remote.map_or(0, |end| end.position);
        let expected_end = body
            .content_length()
            .map(|len| append_end(start, len))
            .transpose()?;
        let seed = if start == 0 {
            Some(0)
        } else {
            remote.and_then(|end| end.crc64)
        };
        let mut request = if remote.is_none() {
            self.options.create_parameter.clone().unwrap_or_default()
        } else {
            let mut request = AppendObjectRequest::default();
            if let Some(payer) = self.request_payer.as_deref() {
                request.set_header(REQUEST_PAYER, payer);
            }
            request
        };
        request.bucket = Some(self.bucket.clone());
        request.key = Some(self.key.clone());
        request.position = Some(start as i64);
        request.init_hash_crc64 = seed;
        request.body = Some(body);
        let options = self.options.operation_options.clone();
        match self
            .client
            .append_object_with_options(&request, options)
            .await
        {
            Ok(result) => {
                let next = result.next_position();
                if next < start as i64 || expected_end.is_some_and(|end| end != next) {
                    return Err(invalid_response(
                        "append response did not confirm a valid end position",
                    ));
                }
                Ok(RemoteEnd {
                    position: next as u64,
                    crc64: result.hash_crc64().parse().ok(),
                })
            }
            Err(err) => {
                if let Some(end) = expected_end.filter(|_| {
                    err.downcast_ref::<ServiceError>()
                        .is_some_and(|err| err.error_code() == "PositionNotEqualToLength")
                }) {
                    match self.head().await {
                        Ok(Some((actual, _))) if actual.position == end as u64 => {
                            return Ok(actual);
                        }
                        _ => {}
                    }
                }
                Err(into_io_error(err))
            }
        }
    }
}

fn append_end(start: u64, len: u64) -> io::Result<i64> {
    start
        .checked_add(len)
        .and_then(|end| i64::try_from(end).ok())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "append position is out of range",
            )
        })
}

fn append_failed() -> io::Error {
    io::Error::new(
        io::ErrorKind::BrokenPipe,
        "append was unsuccessful; reopen the object before continuing",
    )
}

fn into_io_error(err: BoxError) -> io::Error {
    let err = match err.downcast::<io::Error>() {
        Ok(err) => return *err,
        Err(err) => err,
    };
    let kind = match err
        .downcast_ref::<TransportError>()
        .map(TransportError::code)
    {
        Some(TransportErrorCode::Timeout) => io::ErrorKind::TimedOut,
        _ => io::ErrorKind::Other,
    };
    io::Error::new(kind, err)
}
