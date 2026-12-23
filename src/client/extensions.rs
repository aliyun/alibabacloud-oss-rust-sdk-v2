//! Extension methods: questions answered by an operation rather than by a request
//! type of their own. Each one is a thin wrapper -- it builds the underlying request,
//! calls the operation and reads the answer off the result or the error, so anything
//! the wrapper does not know how to read is returned to the caller unchanged.
//!
//! The file-backed wrappers take the request mutably and put it back the way it came.

use std::io;
use std::path::Path;
use std::sync::Arc;

use futures_util::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;

use crate::ClientError;
use crate::FileContent;
use crate::OperationOptions;
use crate::ServiceError;
use crate::fs::{OpenOptions, ReadOnlyFile};
use crate::models::{
    GetBucketAclRequest, GetObjectMetaRequest, GetObjectRequest, PutObjectRequest, PutObjectResult,
};
use crate::types::BODY_CHUNK_SIZE;
use crate::utils::{OpenMode, file_metadata, open_file};

/// The range behavior a download asks with: a range past the end of the object is answered with an
/// error rather than with the whole object.
const RANGE_BEHAVIOR_STANDARD: &str = "standard";

/// The first byte a `Content-Range` value states, as `bytes 6-9/10` states 6.
fn content_range_start(value: &str) -> Option<u64> {
    value
        .split_whitespace()
        .nth(1)?
        .split('-')
        .next()?
        .parse()
        .ok()
}

/// Refuses a request that asks for part of an object, or for a processed form of one. The typed
/// fields state it themselves; of the extension bag only a `Range` header and an `x-oss-process`
/// parameter can, and the behavior a caller set there is overwritten by the download's own.
fn refuse_a_partial_request(request: &GetObjectRequest) -> Result<(), ClientError> {
    let stated_range = request.range.is_some()
        || request.range_behavior.is_some()
        || request
            .get_headers()
            .keys()
            .any(|name| name.eq_ignore_ascii_case("range"));
    if stated_range {
        return Err(ClientError::new(
            "InvalidParameter",
            "get_object_to_file downloads a whole object; the request states a range",
        ));
    }

    if request.process.is_some() || request.get_parameters().contains_key("x-oss-process") {
        return Err(ClientError::new(
            "InvalidParameter",
            "get_object_to_file downloads the object as stored; the request states processing",
        ));
    }

    Ok(())
}

/// Whether the object is missing, as GetObjectMeta reports it.
///
/// A HEAD request carries no body, so most of the time there is no `Code` element to
/// read and the 404 arrives as `BadErrorResponse`; the named code is what a service
/// that does describe the error gives.
fn is_missing_object(error: &ServiceError) -> bool {
    error.error_code() == "NoSuchKey"
        || (error.status_code() == 404 && error.error_code() == "BadErrorResponse")
}

impl super::Client {
    /// Checks whether an object exists.
    ///
    /// The check is a [GetObjectMeta](Self::get_object_meta) call, so it costs one
    /// request and reads only the object's metadata. A missing object answers `false`;
    /// a request that failed for any other reason -- an object not visible to the
    /// credentials, a bad name, a transport that never answered -- is an error rather
    /// than a `false`, because the wrapper cannot tell whether the object exists.
    ///
    /// The call uses the retry and timeout settings from the client configuration.
    /// Call [`Self::is_object_exist_with_options`] to override them for a single check.
    ///
    /// # Arguments
    ///
    /// * `bucket` - The name of the bucket.
    /// * `key` - The name of the object.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing `true` when the object exists, `false` when it
    /// does not, or an error when the check did not answer.
    ///
    /// # Errors
    ///
    /// Any error the metadata request can return, unless it says the object is missing.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    ///
    /// match client.is_object_exist("example-bucket", "example.txt").await {
    ///     Ok(exist) => println!("exists: {}", exist),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn is_object_exist(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        self.is_object_exist_with_options(bucket, key, OperationOptions::default())
            .await
    }

    /// Checks whether an object exists, overriding the retry and timeout settings of
    /// the metadata request.
    ///
    /// # Arguments
    ///
    /// * `bucket` - The name of the bucket.
    /// * `key` - The name of the object.
    /// * `options` - The per-operation options the check is sent with.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let options = OperationOptions {
    ///     retry_max_attempts: Some(1),
    ///     read_write_timeout: Some(Duration::from_secs(5)),
    ///     ..Default::default()
    /// };
    ///
    /// match client
    ///     .is_object_exist_with_options("example-bucket", "example.txt", options)
    ///     .await
    /// {
    ///     Ok(exist) => println!("exists: {}", exist),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn is_object_exist_with_options(
        &self,
        bucket: &str,
        key: &str,
        options: OperationOptions,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        let request = GetObjectMetaRequest {
            bucket: Some(bucket.to_string()),
            key: Some(key.to_string()),
            ..Default::default()
        };

        match self.get_object_meta_with_options(&request, options).await {
            Ok(_) => Ok(true),
            Err(err) => {
                let missing = err
                    .downcast_ref::<ServiceError>()
                    .is_some_and(is_missing_object);
                if missing { Ok(false) } else { Err(err) }
            }
        }
    }

    /// Checks whether a bucket exists.
    ///
    /// The check is a [GetBucketAcl](Self::get_bucket_acl) call, which needs the
    /// `oss:GetBucketAcl` permission: a bucket that exists but is not visible to the
    /// credentials still answers `true`, because the service did tell the wrapper about
    /// it. Only `NoSuchBucket` answers `false`; a request that never reached the service
    /// is an error, since nothing was learned about the bucket.
    ///
    /// The call uses the retry and timeout settings from the client configuration.
    /// Call [`Self::is_bucket_exist_with_options`] to override them for a single check.
    ///
    /// # Arguments
    ///
    /// * `bucket` - The name of the bucket.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing `true` when the bucket exists, `false` when it
    /// does not, or an error when the check did not answer.
    ///
    /// # Errors
    ///
    /// Any error the ACL request can return, unless it is a response from the service.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    ///
    /// match client.is_bucket_exist("example-bucket").await {
    ///     Ok(exist) => println!("exists: {}", exist),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn is_bucket_exist(
        &self,
        bucket: &str,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        self.is_bucket_exist_with_options(bucket, OperationOptions::default())
            .await
    }

    /// Checks whether a bucket exists, overriding the retry and timeout settings of the
    /// ACL request.
    ///
    /// # Arguments
    ///
    /// * `bucket` - The name of the bucket.
    /// * `options` - The per-operation options the check is sent with.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let options = OperationOptions {
    ///     retry_max_attempts: Some(1),
    ///     ..Default::default()
    /// };
    ///
    /// match client
    ///     .is_bucket_exist_with_options("example-bucket", options)
    ///     .await
    /// {
    ///     Ok(exist) => println!("exists: {}", exist),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn is_bucket_exist_with_options(
        &self,
        bucket: &str,
        options: OperationOptions,
    ) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
        let request = GetBucketAclRequest {
            bucket: Some(bucket.to_string()),
            ..Default::default()
        };

        match self.get_bucket_acl_with_options(&request, options).await {
            Ok(_) => Ok(true),
            Err(err) => {
                let missing = err
                    .downcast_ref::<ServiceError>()
                    .map(|error| error.error_code() == "NoSuchBucket");

                match missing {
                    Some(true) => Ok(false),
                    Some(false) => Ok(true),
                    None => Err(err),
                }
            }
        }
    }

    /// Uploads an object from a local file.
    ///
    /// The file is handed to the transport chunk by chunk, which keeps a large upload out
    /// of memory, and an attempt that is retried re-opens the file and reads it from the
    /// beginning. The upload reports through `request.progress` and, when the CRC64
    /// feature of the client is on, is checked against the value the service states, as
    /// with [`Self::put_object`].
    ///
    /// The request is read and written in place: `request.body` is set to the file while
    /// the upload runs and is cleared again when the call ends, including a call whose
    /// future was dropped before it returned. A request that already carries a body is
    /// refused, and that body is kept.
    ///
    /// The call uses the retry and timeout settings from the client configuration.
    /// Call [`Self::put_object_from_file_with_options`] to override them for a single
    /// upload.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectRequest` naming the bucket and the key, whose body
    ///   field is filled in by this call.
    /// * `filepath` - The path of the local file to read.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutObjectResult` of the upload, or an error.
    ///
    /// # Errors
    ///
    /// An error when `request.body` is already set, when the path cannot be probed, or
    /// when the upload fails. A path that is gone or unreadable by the time the transport
    /// opens it fails as a short body.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::models::PutObjectRequest;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut request = PutObjectRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     key: Some("example.txt".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client
    ///     .put_object_from_file(&mut request, "path/to/example.txt")
    ///     .await
    /// {
    ///     Ok(result) => println!("uploaded with etag {:?}", result.etag()),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn put_object_from_file(
        &self,
        request: &mut PutObjectRequest,
        filepath: impl AsRef<Path>,
    ) -> Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        self.put_object_from_file_with_options(request, filepath, OperationOptions::default())
            .await
    }

    /// Uploads an object from a local file, overriding the retry and timeout settings of
    /// the upload.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectRequest` naming the bucket and the key, whose body
    ///   field is filled in by this call.
    /// * `filepath` - The path of the local file to read.
    /// * `options` - The per-operation options the upload is sent with.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::models::PutObjectRequest;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut request = PutObjectRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     key: Some("data.bin".to_string()),
    ///     ..Default::default()
    /// };
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(10))
    ///     .with_timeout(Duration::from_secs(600));
    ///
    /// match client
    ///     .put_object_from_file_with_options(&mut request, "path/to/data.bin", options)
    ///     .await
    /// {
    ///     Ok(result) => println!("uploaded with etag {:?}", result.etag()),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn put_object_from_file_with_options(
        &self,
        request: &mut PutObjectRequest,
        filepath: impl AsRef<Path>,
        options: OperationOptions,
    ) -> Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        if request.body.is_some() {
            return Err(Box::new(ClientError::new(
                "InvalidParameter",
                "request.body is set",
            )));
        }

        let path = filepath.as_ref();
        let meta = file_metadata(path).await?;
        if !meta.is_file() {
            let kind = if meta.is_dir() {
                io::ErrorKind::IsADirectory
            } else {
                io::ErrorKind::InvalidInput
            };
            return Err(Box::new(io::Error::new(
                kind,
                format!("{} is not a regular file", path.display()),
            )));
        }

        request.body = Some(Arc::new(FileContent::new(path, 0, Some(meta.len()))));
        let guard = FileBodyGuard { request };
        self.put_object_with_options(&*guard.request, options).await
    }

    /// Downloads an object to a local file.
    ///
    /// The file is opened before the object is asked for, emptying what was at the path, and the
    /// body is written into it as it arrives. A download that ends in an error leaves the bytes it
    /// had written. A body that breaks part way through is asked for again from the offset the file
    /// reached, until the object arrives or a request fails -- the ETag the answers state is what
    /// says they describe the same object.
    ///
    /// The object is read as stored: a request that states a range, a range behavior or a
    /// processing parameter -- in its fields or in its custom headers and query parameters -- is
    /// refused. Every request is sent in the standard range behavior, and what the caller set is
    /// put back on the request before the call returns.
    ///
    /// The call uses the retry and timeout settings from the client configuration. Call
    /// [`Self::get_object_to_file_with_options`] to override them for a single download.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectRequest` naming the bucket and the key.
    /// * `filepath` - The path the object is written to. Its directory has to exist.
    ///
    /// # Returns
    ///
    /// Returns a `Result` holding `()` once the whole object is at `filepath`, or an error. The
    /// bytes are with the operating system then, which is not the same as being on the storage.
    ///
    /// # Errors
    ///
    /// An error when the request states a range or processing, when the file cannot be opened or
    /// written, or when the download fails. Each of them leaves a partial file at the path.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::models::GetObjectRequest;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut request = GetObjectRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     key: Some("example.txt".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_to_file(&mut request, "path/to/example.txt").await {
    ///     Ok(_) => println!("downloaded to path/to/example.txt"),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn get_object_to_file(
        &self,
        request: &mut GetObjectRequest,
        filepath: impl AsRef<Path>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.get_object_to_file_with_options(request, filepath, OperationOptions::default())
            .await
    }

    /// Downloads an object to a local file, overriding the retry and timeout settings of the
    /// requests it sends.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectRequest` naming the bucket and the key.
    /// * `filepath` - The path the object is written to. Its directory has to exist.
    /// * `options` - The per-operation options every request of the download is sent with.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::models::GetObjectRequest;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut request = GetObjectRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     key: Some("data.bin".to_string()),
    ///     ..Default::default()
    /// };
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30))
    ///     .with_timeout(Duration::from_secs(600));
    ///
    /// match client
    ///     .get_object_to_file_with_options(&mut request, "path/to/data.bin", options)
    ///     .await
    /// {
    ///     Ok(_) => println!("downloaded to path/to/data.bin"),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn get_object_to_file_with_options(
        &self,
        request: &mut GetObjectRequest,
        filepath: impl AsRef<Path>,
        options: OperationOptions,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if let Err(err) = refuse_a_partial_request(&*request) {
            return Err(Box::new(err));
        }

        // The file is opened before the object is asked for.
        let mut file = open_file(filepath.as_ref(), OpenMode::Write).await?;
        let ask = ResumeGuard::new(request);
        let mut buf = vec![0u8; BODY_CHUNK_SIZE];
        let mut written: u64 = 0;
        let mut stated: Option<String> = None;

        loop {
            let mut result = self
                .get_object_with_options(&*ask.request, options.clone())
                .await?;

            // A resumed stretch answers with the range that was asked for.
            if written > 0
                && (result.status() != 206
                    || content_range_start(result.content_range()) != Some(written))
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "the resumed response states {:?} where the file holds {written} bytes",
                        result.content_range()
                    ),
                )
                .into());
            }

            // Of the same object, which the ETag says.
            let etag = result.etag();
            if !etag.is_empty() {
                match &stated {
                    Some(wanted) if etag != wanted => {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            format!(
                                "the resumed response states {etag} where the download started at {wanted}"
                            ),
                        )
                        .into());
                    }
                    Some(_) => {}
                    None => stated = Some(etag.to_string()),
                }
            }

            let mut reader = result.take_body().into_async_read();
            loop {
                match reader.read(&mut buf).await {
                    Ok(0) => {
                        // The last stretch can still be on its way to the file.
                        file.flush().await?;
                        return Ok(());
                    }
                    Ok(n) => {
                        if let Err(err) = file.write_all(&buf[..n]).await {
                            return Err(err.into());
                        }
                        written += n as u64;
                    }
                    // What a break cost is with the file, and the next request asks for it back.
                    Err(_) => break,
                }
            }
            ask.request.range = Some(format!("bytes={}-", written));
        }
    }

    /// Opens a whole object for single-stream reading and seeking.
    ///
    /// Seeking only moves the cursor; a later read may send a range request. Call
    /// [`Self::open_object_with_options`] to enable concurrent prefetch.
    ///
    /// # Arguments
    ///
    /// * `bucket` - The name of the bucket.
    /// * `key` - The name of the object.
    ///
    /// # Returns
    ///
    /// Returns a [`ReadOnlyFile`] with metadata from HEAD; the body is fetched on demand.
    ///
    /// # Errors
    ///
    /// An error if the bucket or key is empty or the HEAD request fails.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// match client.open_object("example-bucket", "data.bin").await {
    ///     Ok(file) => println!("object length: {:?}", file.metadata().content_length()),
    ///     Err(err) => eprintln!("Error: {}", err),
    /// }
    /// # })
    /// ```
    pub async fn open_object(
        &self,
        bucket: &str,
        key: &str,
    ) -> Result<ReadOnlyFile, Box<dyn std::error::Error + Send + Sync>> {
        self.open_object_with_options(bucket, key, &OpenOptions::default())
            .await
    }

    /// Opens a whole object with optional concurrent prefetch.
    ///
    /// Opening fetches metadata with HEAD; reads fetch the body on demand. Prefetch can start
    /// after the configured sequential read threshold if the object's length and an ETag or
    /// Last-Modified header are known. Reaching the out-of-order read threshold disables
    /// prefetch for this handle. As with [`Self::open_object`], seeking only moves the cursor.
    ///
    /// # Arguments
    ///
    /// * `bucket` - The name of the bucket.
    /// * `key` - The name of the object.
    /// * `options` - The [`OpenOptions`] selecting the version, prefetch, and per-request settings.
    ///
    /// # Errors
    ///
    /// The same errors as [`Self::open_object`], or an error if enabled prefetch options exceed
    /// the supported window limits.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::fs::OpenOptions;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::io::SeekFrom;
    /// # use tokio::io::{AsyncReadExt, AsyncSeekExt};
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let options = OpenOptions::default()
    ///     .enable_prefetch(true)
    ///     .version_id("example-version-id")
    ///     .operation_options(OperationOptions::default().with_retry_max_attempts(4));
    /// let mut file = client
    ///     .open_object_with_options("example-bucket", "data.bin", &options)
    ///     .await
    ///     .unwrap();
    ///
    /// let mut header = [0; 4];
    /// file.read_exact(&mut header).await.unwrap();
    ///
    /// file.seek(SeekFrom::Start(1024)).await.unwrap();
    /// let mut data = [0; 4];
    /// file.read_exact(&mut data).await.unwrap();
    /// # })
    /// ```
    pub async fn open_object_with_options(
        &self,
        bucket: &str,
        key: &str,
        options: &OpenOptions,
    ) -> Result<ReadOnlyFile, Box<dyn std::error::Error + Send + Sync>> {
        ReadOnlyFile::open(self.clone(), bucket, key, options).await
    }
}

/// Clears the body a file upload set, once the upload is over.
///
/// A future dropped mid-upload -- an outer `select!`, a task abort -- runs this drop, which
/// leaves the request reusable rather than holding on to a file body nobody set there.
struct FileBodyGuard<'a> {
    request: &'a mut PutObjectRequest,
}

impl Drop for FileBodyGuard<'_> {
    fn drop(&mut self) {
        self.request.body = None;
    }
}

/// The request a download sends, with the range and the range behavior it sets put back once it is
/// over -- also when the future is dropped mid-download.
struct ResumeGuard<'a> {
    request: &'a mut GetObjectRequest,
    range: Option<String>,
    range_behavior: Option<String>,
}

impl<'a> ResumeGuard<'a> {
    fn new(request: &'a mut GetObjectRequest) -> Self {
        Self {
            range: request.range.clone(),
            range_behavior: request
                .range_behavior
                .replace(RANGE_BEHAVIOR_STANDARD.to_string()),
            request,
        }
    }
}

impl Drop for ResumeGuard<'_> {
    fn drop(&mut self) {
        self.request.range = self.range.take();
        self.request.range_behavior = self.range_behavior.take();
    }
}
