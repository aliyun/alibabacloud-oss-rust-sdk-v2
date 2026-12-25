//! Asynchronous file handles for OSS objects.

#[cfg(test)]
mod append_tests;
mod appender;
mod range;
mod reader;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod write_tests;
mod writer;

use std::borrow::Cow;
use std::io::{self, SeekFrom};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use tokio::io::ReadBuf;

use crate::client::Client;
use crate::models::{AppendObjectRequest, GetObjectRequest, HeadObjectRequest, PutObjectRequest};
use crate::types::BoxError;
use crate::utils::{is_valid_bucket_name, is_valid_object_name};
use crate::{ByteContent, ClientError, Headers, OperationOptions};

use self::appender::Appender;
use self::range::{Source, content_length, invalid_response};
use self::reader::Reader;
use self::writer::{MAX_PART_SIZE, MIN_PART_SIZE, Writer, invalid_checkpoint};

const DEFAULT_PREFETCH_CHUNK_SIZE: usize = 6 * 1024 * 1024;
const DEFAULT_PREFETCH_NUM: usize = 3;
const DEFAULT_PREFETCH_THRESHOLD: u64 = 20 * 1024 * 1024;
const DEFAULT_OUT_OF_ORDER_READ_THRESHOLD: usize = 3;

/// Options for opening a [`ReadOnlyFile`]; prefetch is disabled by default.
#[derive(Clone, Debug)]
pub struct OpenOptions {
    enable_prefetch: bool,
    chunk_size: usize,
    prefetch_num: usize,
    prefetch_threshold: u64,
    out_of_order_read_threshold: usize,
    version_id: Option<String>,
    operation_options: OperationOptions,
}

impl Default for OpenOptions {
    fn default() -> Self {
        Self {
            enable_prefetch: false,
            chunk_size: DEFAULT_PREFETCH_CHUNK_SIZE,
            prefetch_num: DEFAULT_PREFETCH_NUM,
            prefetch_threshold: DEFAULT_PREFETCH_THRESHOLD,
            out_of_order_read_threshold: DEFAULT_OUT_OF_ORDER_READ_THRESHOLD,
            version_id: None,
            operation_options: OperationOptions::default(),
        }
    }
}

impl OpenOptions {
    /// Enables or disables concurrent prefetch for sequential reads.
    pub fn enable_prefetch(mut self, enabled: bool) -> Self {
        self.enable_prefetch = enabled;
        self
    }

    /// Sets the bytes per prefetched range; zero uses the default of 6 MiB.
    pub fn chunk_size(mut self, bytes: usize) -> Self {
        self.chunk_size = if bytes == 0 {
            DEFAULT_PREFETCH_CHUNK_SIZE
        } else {
            bytes
        };
        self
    }

    /// Sets the number of ranges in the prefetch window; zero uses the default of three.
    pub fn prefetch_num(mut self, count: usize) -> Self {
        self.prefetch_num = if count == 0 {
            DEFAULT_PREFETCH_NUM
        } else {
            count
        };
        self
    }

    /// Sets the sequential bytes required to start prefetch; defaults to 20 MiB,
    /// and zero starts immediately when possible.
    pub fn prefetch_threshold(mut self, bytes: u64) -> Self {
        self.prefetch_threshold = bytes;
        self
    }

    /// Sets how many out-of-order reads during prefetch trigger permanent
    /// single-stream fallback; zero uses the default of three.
    pub fn out_of_order_read_threshold(mut self, count: usize) -> Self {
        self.out_of_order_read_threshold = if count == 0 {
            DEFAULT_OUT_OF_ORDER_READ_THRESHOLD
        } else {
            count
        };
        self
    }

    /// Selects an object version; by default no version is specified.
    pub fn version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }

    /// Overrides client defaults for HEAD and every GET issued by the file.
    /// The file ignores `timeout_only` and uses the transport default when
    /// `read_write_timeout` is set to `Duration::MAX`.
    pub fn operation_options(mut self, mut options: OperationOptions) -> Self {
        options.timeout_only = false;
        if options.read_write_timeout == Some(std::time::Duration::MAX) {
            options.read_write_timeout = None;
        }
        self.operation_options = options;
        self
    }

    fn validate(&self) -> io::Result<()> {
        if self.enable_prefetch
            && (self.prefetch_num > 32
                || self
                    .chunk_size
                    .checked_mul(self.prefetch_num)
                    .is_none_or(|size| size > 64 * 1024 * 1024))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "prefetch supports at most 32 slots and 64 MiB per window",
            ));
        }
        Ok(())
    }
}

/// A snapshot of object metadata taken when a file is opened.
#[derive(Clone, Debug, Default)]
pub struct ObjectMetadata {
    headers: Headers,
    len: Option<u64>,
}

impl ObjectMetadata {
    /// The object's length, if the opening HEAD supplies it.
    pub fn content_length(&self) -> Option<u64> {
        self.len
    }

    /// The entity tag returned by the opening HEAD.
    pub fn etag(&self) -> Option<&str> {
        self.headers.get("ETag")
    }

    /// The version returned by the opening HEAD.
    pub fn version_id(&self) -> Option<&str> {
        self.headers.get("x-oss-version-id")
    }

    /// The response headers returned by the opening HEAD.
    pub fn headers(&self) -> &Headers {
        &self.headers
    }
}

/// An OSS object reader implementing Tokio and futures async read and seek traits.
/// Reads that fetch data require an ETag or Last-Modified header from the opening HEAD.
#[must_use]
pub struct ReadOnlyFile {
    metadata: ObjectMetadata,
    reader: Reader<'static>,
}

impl ReadOnlyFile {
    /// The metadata returned when this file was opened.
    pub fn metadata(&self) -> &ObjectMetadata {
        &self.metadata
    }

    pub(crate) async fn open(
        client: Client,
        bucket: &str,
        key: &str,
        options: &OpenOptions,
    ) -> Result<Self, BoxError> {
        let (metadata, reader) =
            open_object_reader(Cow::Owned(client), bucket, key, options).await?;
        Ok(Self { metadata, reader })
    }
}

impl std::fmt::Debug for ReadOnlyFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ReadOnlyFile")
            .field("len", &self.metadata.content_length())
            .field("position", &self.reader.position())
            .finish()
    }
}

pub(crate) async fn open_object_reader<'a>(
    client: Cow<'a, Client>,
    bucket: &str,
    key: &str,
    options: &OpenOptions,
) -> Result<(ObjectMetadata, Reader<'a>), BoxError> {
    options.validate()?;
    let mut head = HeadObjectRequest {
        bucket: Some(bucket.to_owned()),
        key: Some(key.to_owned()),
        version_id: options.version_id.clone(),
        ..Default::default()
    };
    // The client's byte offsets must remain in the same representation as the server's ranges.
    head.set_header("Accept-Encoding", "identity");
    let operation_options = options.operation_options.clone();
    let result = client
        .head_object_with_options(&head, operation_options.clone())
        .await?;
    if result.status() != 200 || result.headers().get("Content-Range").is_some() {
        return Err(invalid_response("opening a file requires a complete HEAD response").into());
    }
    let metadata = ObjectMetadata {
        len: content_length(result.headers())?,
        headers: result.headers().clone(),
    };
    let request = GetObjectRequest {
        bucket: head.bucket,
        key: head.key,
        version_id: head.version_id,
        common: head.common,
        ..Default::default()
    };
    let source = Source::new(client, request, operation_options, &metadata);
    let reader = Reader::new(source, options.clone(), metadata.len);
    Ok((metadata, reader))
}

impl tokio::io::AsyncRead for ReadOnlyFile {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.get_mut().reader.poll_read(cx, buf)
    }
}

impl tokio::io::AsyncSeek for ReadOnlyFile {
    fn start_seek(self: Pin<&mut Self>, pos: SeekFrom) -> io::Result<()> {
        self.get_mut().reader.seek(pos).map(|_| ())
    }

    fn poll_complete(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<u64>> {
        Poll::Ready(Ok(self.reader.position()))
    }
}

impl futures_util::io::AsyncRead for ReadOnlyFile {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        let mut buf = ReadBuf::new(buf);
        ready!(self.get_mut().reader.poll_read(cx, &mut buf))?;
        Poll::Ready(Ok(buf.filled().len()))
    }
}

impl futures_util::io::AsyncSeek for ReadOnlyFile {
    fn poll_seek(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        pos: SeekFrom,
    ) -> Poll<io::Result<u64>> {
        Poll::Ready(self.get_mut().reader.seek(pos))
    }
}

const DEFAULT_PART_SIZE: usize = 6 * 1024 * 1024;
const DEFAULT_PARALLEL_NUM: usize = 3;

/// Settings for a sequential [`WriteOnlyFile`].
#[derive(Clone)]
pub struct CreateOptions {
    part_size: usize,
    parallel_num: usize,
    background_io: bool,
    create_parameter: PutObjectRequest,
    operation_options: OperationOptions,
}

impl std::fmt::Debug for CreateOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateOptions")
            .field("part_size", &self.part_size)
            .field("parallel_num", &self.parallel_num)
            .field("background_io", &self.background_io)
            .field("operation_options", &self.operation_options)
            .finish_non_exhaustive()
    }
}

impl Default for CreateOptions {
    fn default() -> Self {
        Self {
            part_size: DEFAULT_PART_SIZE,
            parallel_num: DEFAULT_PARALLEL_NUM,
            background_io: true,
            create_parameter: PutObjectRequest::default(),
            operation_options: OperationOptions::default(),
        }
    }
}

impl CreateOptions {
    /// Sets the size of each full part; zero uses the default of 6 MiB.
    pub fn part_size(mut self, bytes: usize) -> Self {
        self.part_size = if bytes == 0 { DEFAULT_PART_SIZE } else { bytes };
        self
    }

    /// Sets the maximum number of concurrent part uploads; zero uses the default of three.
    pub fn parallel_num(mut self, count: usize) -> Self {
        self.parallel_num = if count == 0 {
            DEFAULT_PARALLEL_NUM
        } else {
            count
        };
        self
    }

    /// Uses the Tokio runtime active when creating or resuming the writer by default; `false` drives uploads only while the caller polls.
    pub fn background_io(mut self, enabled: bool) -> Self {
        self.background_io = enabled;
        self
    }

    /// Keeps supported object attributes and `x-oss-request-payer`; ignores other request settings.
    pub fn create_parameter(mut self, request: PutObjectRequest) -> Self {
        let mut template = PutObjectRequest {
            cache_control: request.cache_control,
            content_disposition: request.content_disposition,
            content_encoding: request.content_encoding,
            content_type: request.content_type,
            expires: request.expires,
            forbid_overwrite: request.forbid_overwrite,
            server_side_encryption: request.server_side_encryption,
            server_side_data_encryption: request.server_side_data_encryption,
            server_side_encryption_key_id: request.server_side_encryption_key_id,
            tagging: request.tagging,
            object_acl: request.object_acl,
            storage_class: request.storage_class,
            metadata: request.metadata,
            ..Default::default()
        };
        if let Some((_, payer)) = request
            .common
            .headers
            .into_iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("x-oss-request-payer"))
        {
            template.set_header("x-oss-request-payer", payer);
        }
        self.create_parameter = template;
        self
    }

    /// Overrides the operation options for every request issued by the writer.
    pub fn operation_options(mut self, options: OperationOptions) -> Self {
        self.operation_options = options;
        self
    }

    fn validate(&self) -> io::Result<()> {
        if self.part_size < MIN_PART_SIZE || self.part_size as u64 > MAX_PART_SIZE {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "part size must be between 100 KiB and 5 GiB",
            ));
        }
        if self
            .parallel_num
            .checked_add(1)
            .and_then(|count| count.checked_mul(self.part_size))
            .is_none_or(|size| size > isize::MAX as usize)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the multipart buffer size is out of range",
            ));
        }
        Ok(())
    }
}

/// A snapshot of the complete, contiguous parts confirmed by OSS.
#[derive(Clone, Debug)]
pub struct WriteCheckpoint {
    /// The multipart upload ID.
    pub upload_id: String,
    /// The size of a full part in bytes.
    pub part_size: u64,
    /// The byte offset from which the caller must replay data.
    pub offset: u64,
    /// The checksum of the confirmed prefix, if available.
    pub crc64: Option<u64>,
}

impl WriteCheckpoint {
    fn validate(&self) -> io::Result<usize> {
        let part_size = self.checked_part_size()?;
        if self.upload_id.trim().is_empty() || !self.offset.is_multiple_of(self.part_size) {
            return Err(invalid_checkpoint("invalid upload ID or confirmed offset"));
        }
        Ok(part_size)
    }

    fn checked_part_size(&self) -> io::Result<usize> {
        if !(MIN_PART_SIZE as u64..=MAX_PART_SIZE).contains(&self.part_size) {
            return Err(invalid_checkpoint("part size is out of range"));
        }
        usize::try_from(self.part_size).map_err(|_| invalid_checkpoint("part size is out of range"))
    }
}

/// A sequential OSS object writer; closing publishes the object, while flushing only uploads buffered data.
/// By default, queued parts keep uploading on the Tokio runtime active when the writer was created or resumed.
#[must_use = "the object is not published until the writer is closed"]
pub struct WriteOnlyFile {
    writer: Writer<'static>,
}

impl WriteOnlyFile {
    pub(crate) fn create(
        client: Client,
        bucket: &str,
        key: &str,
        options: &CreateOptions,
    ) -> Result<Self, BoxError> {
        if !is_valid_bucket_name(bucket) {
            return Err(ClientError::new("InvalidParameter", "input.bucket is invalid").into());
        }
        if !is_valid_object_name(key) {
            return Err(ClientError::new("InvalidParameter", "input.key is invalid").into());
        }
        options.validate()?;
        Ok(Self {
            writer: Writer::new(Cow::Owned(client), bucket, key, options)?,
        })
    }

    pub(crate) async fn resume(
        client: Client,
        bucket: &str,
        key: &str,
        checkpoint: &WriteCheckpoint,
        options: &CreateOptions,
    ) -> Result<Self, BoxError> {
        let part_size = checkpoint.validate()?;
        let options = options.clone().part_size(part_size);
        let mut file = Self::create(client, bucket, key, &options)?;
        file.writer.restore(checkpoint).await?;
        Ok(file)
    }

    /// Returns the absolute write cursor, including buffered and in-flight data.
    pub fn position(&self) -> u64 {
        self.writer.position()
    }

    /// Snapshots contiguous confirmed full parts without polling uploads. Returns `None` until an upload ID is known; the snapshot remains available after commit or abort, but cannot then be used to resume.
    pub fn checkpoint(&self) -> Option<WriteCheckpoint> {
        self.writer.checkpoint()
    }

    /// Discards the upload without publishing the object; dropping the writer does not send an abort request.
    pub async fn abort(&mut self) -> io::Result<()> {
        std::future::poll_fn(|cx| self.writer.poll_abort(cx)).await
    }
}

impl std::fmt::Debug for WriteOnlyFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WriteOnlyFile")
            .field("position", &self.writer.position())
            .field("checkpoint", &self.writer.checkpoint())
            .finish()
    }
}

impl tokio::io::AsyncWrite for WriteOnlyFile {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().writer.poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().writer.poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().writer.poll_shutdown(cx)
    }
}

impl futures_util::io::AsyncWrite for WriteOnlyFile {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().writer.poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().writer.poll_flush(cx)
    }

    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().writer.poll_shutdown(cx)
    }
}

/// Options for opening an [`AppendOnlyFile`].
///
/// The default handle appends through [`tokio::io::AsyncWrite`]; [`AppendOptions::direct`]
/// switches it to the confirmed [`AppendOnlyFile::write_bytes`] and
/// [`AppendOnlyFile::write_stream`] calls.
#[derive(Clone, Default)]
pub struct AppendOptions {
    create_parameter: Option<AppendObjectRequest>,
    operation_options: OperationOptions,
    direct: bool,
}

impl std::fmt::Debug for AppendOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppendOptions")
            .field("operation_options", &self.operation_options)
            .field("direct", &self.direct)
            .finish_non_exhaustive()
    }
}

impl AppendOptions {
    /// Appends only after OSS confirms each call through `write_bytes` and `write_stream`, and
    /// makes the `AsyncWrite` methods return `Unsupported`; defaults to `false`.
    pub fn direct(mut self, enabled: bool) -> Self {
        self.direct = enabled;
        self
    }

    /// Sets the request that creates the object.
    ///
    /// Object attributes, custom headers and `metadata` travel with the append that creates the
    /// object, and an object that already exists ignores them. `bucket`, `key`, `position`, `body`,
    /// `content_length`, `content_md5` and `init_hash_crc64` are dropped from the template. Its
    /// `x-oss-request-payer` header applies to the opening HEAD and to every append.
    pub fn create_parameter(mut self, request: AppendObjectRequest) -> Self {
        let mut template = AppendObjectRequest {
            bucket: None,
            key: None,
            position: None,
            body: None,
            content_length: None,
            content_md5: None,
            init_hash_crc64: None,
            ..request
        };
        template.common.headers.retain(|name, _| {
            !name.eq_ignore_ascii_case("content-length")
                && !name.eq_ignore_ascii_case("content-md5")
        });
        self.create_parameter = Some(template);
        self
    }

    /// Sets operation options for the opening HEAD and every append request. A body that cannot be
    /// replayed is sent once, whatever the retry budget says.
    pub fn operation_options(mut self, options: OperationOptions) -> Self {
        self.operation_options = options;
        self
    }
}

/// An append-only handle over an Appendable object; every write goes to the end of the object.
///
/// Opening sends one HEAD request and starts at the offset OSS reports. A missing object starts at
/// 0 and the first append creates it with the attributes from
/// [`AppendOptions::create_parameter`](AppendOptions::create_parameter); an object that is not
/// Appendable is rejected.
///
/// Each write issues one AppendObject request, so a caller that wants fewer requests batches its
/// data first. In the default mode the [`tokio::io::AsyncWrite`] methods accept a write once the
/// previous append is confirmed, `flush` waits for a response, and `shutdown` flushes and closes
/// the handle. In direct mode [`AppendOnlyFile::write_bytes`] and [`AppendOnlyFile::write_stream`]
/// return after OSS confirms their append, and the `AsyncWrite` methods return `Unsupported`.
/// [`AppendOnlyFile::position`] counts confirmed bytes only.
///
/// A write that OSS rejects is reported by the call that waits for the response. In direct mode
/// the handle stays usable and the next call retries from the same position. On the
/// [`tokio::io::AsyncWrite`] path a failure ends the session, and later writes return `BrokenPipe`
/// until the file is reopened. One case recovers on its own: after a lost response, the handle
/// checks HEAD and counts the append as confirmed when the object already ends where it would
/// have.
///
/// Dropping the handle sends no request. An append that was already in flight can still land, so
/// the object can end up longer than the last observed position.
///
/// While the upload CRC64 check is on, each append continues the CRC64 of the previous one, which
/// lets the client report a mismatched object. [`ObjectMetadata`] keeps the HEAD snapshot taken
/// when the file was opened and is never refreshed.
pub struct AppendOnlyFile {
    metadata: ObjectMetadata,
    appender: Appender<'static>,
}

impl AppendOnlyFile {
    /// Returns the HEAD snapshot taken when this file was opened; a missing object leaves the
    /// headers empty and the length absent. Appends never refresh it.
    pub fn metadata(&self) -> &ObjectMetadata {
        &self.metadata
    }

    pub(crate) async fn open(
        client: Client,
        bucket: &str,
        key: &str,
        options: &AppendOptions,
    ) -> io::Result<Self> {
        let (metadata, appender) = Appender::open(Cow::Owned(client), bucket, key, options).await?;
        Ok(Self { metadata, appender })
    }

    /// Returns the end offset OSS has confirmed, which is the position the next append uses.
    pub fn position(&self) -> u64 {
        self.appender.position()
    }

    /// Appends the bytes and returns how many the handle accepted.
    ///
    /// An empty slice sends nothing. In direct mode the call returns after OSS confirms the
    /// append; otherwise `flush` waits for the response.
    pub async fn write_bytes(&mut self, data: &[u8]) -> io::Result<usize> {
        self.appender.write_bytes(data).await
    }

    /// Appends a stream and returns the byte count OSS confirmed.
    ///
    /// The stream needs no known length. This call needs direct mode, and a confirmed count above
    /// `usize::MAX` advances the position while the call returns an error.
    pub async fn write_stream(&mut self, content: Arc<dyn ByteContent>) -> io::Result<usize> {
        self.appender.write_stream(content).await
    }
}

impl std::fmt::Debug for AppendOnlyFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppendOnlyFile")
            .field("position", &self.position())
            .finish_non_exhaustive()
    }
}

impl tokio::io::AsyncWrite for AppendOnlyFile {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().appender.poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().appender.poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().appender.poll_shutdown(cx)
    }
}

impl futures_util::io::AsyncWrite for AppendOnlyFile {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.get_mut().appender.poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().appender.poll_flush(cx)
    }

    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().appender.poll_shutdown(cx)
    }
}
