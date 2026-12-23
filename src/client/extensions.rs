//! Extension methods: questions answered by an operation rather than by a request
//! type of their own. Each one is a thin wrapper -- it builds the underlying request,
//! calls the operation and reads the answer off the result or the error, so anything
//! the wrapper does not know how to read is returned to the caller unchanged.
//!
//! The file-backed wrappers live here too. They take the request mutably, set its body to
//! the file for the duration of the call and clear it again before returning.

use std::io;
use std::path::Path;
use std::sync::Arc;

use crate::ClientError;
use crate::FileContent;
use crate::OperationOptions;
use crate::ServiceError;
use crate::models::{GetBucketAclRequest, GetObjectMetaRequest, PutObjectRequest, PutObjectResult};
use crate::utils::file_metadata;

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
