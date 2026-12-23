//! Client methods for object basic operations.

use std::future::Future;

use crate::OperationOptions;
use crate::check_crc64;
use crate::models::{
    AppendObjectRequest, AppendObjectResult, AsyncProcessObjectRequest, AsyncProcessObjectResult,
    CleanRestoredObjectRequest, CleanRestoredObjectResult, CopyObjectRequest, CopyObjectResult,
    DeleteMultipleObjectsRequest, DeleteMultipleObjectsResult, DeleteObjectRequest,
    DeleteObjectResult, GetObjectMetaRequest, GetObjectMetaResult, GetObjectRequest,
    GetObjectResult, HeadObjectRequest, HeadObjectResult, ProcessObjectRequest,
    ProcessObjectResult, PutObjectRequest, PutObjectResult, RestoreObjectRequest,
    RestoreObjectResult, SealAppendObjectRequest, SealAppendObjectResult,
};
use crate::transform;

impl super::Client {
    /// Uploads an object to the OSS bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectRequest` containing the necessary
    ///   information for the upload.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutObjectResult` if the upload is
    /// successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::PutObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::RequestBody;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     body: Some(RequestBody::from_string("Content of the object")),
    ///     object_acl: Some("default".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_object(&request).await {
    ///     Ok(put_object_result) => {
    ///         println!("Object uploaded successfully: {:?}", put_object_result.etag());
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_object<'a>(
        &'a self,
        request: &'a PutObjectRequest,
    ) -> impl Future<Output = Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_object_with_options(request, OperationOptions::default())
    }

    /// Uploads an object to the OSS bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_object`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectRequest` containing the necessary
    ///   information for the upload.
    /// * `options` - The `OperationOptions` overriding the retry budget, the
    ///   read/write budget and the span of a single attempt.
    ///
    /// # Examples
    ///
    /// A body taken from a file is handed over chunk by chunk: the read/write budget
    /// restarts at every chunk that moves, and the span names the whole transfer.
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::PutObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::RequestBody;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("data.bin".to_string()),
    ///     body: Some(RequestBody::from_file("path/to/data.bin")),
    ///     object_acl: Some("default".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(10))
    ///     .with_timeout(Duration::from_secs(60));
    ///
    /// match client.put_object_with_options(&request, options).await {
    ///     Ok(put_object_result) => {
    ///         println!("Object uploaded successfully: {:?}", put_object_result.etag());
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    ///
    /// A small payload can run one attempt on its span alone: `timeout_only` leaves the
    /// stall clocks out, and the attempt ends at `timeout`.
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::PutObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::RequestBody;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("state.json".to_string()),
    ///     body: Some(RequestBody::from_bytes(br#"{"status":"ok"}"#.to_vec())),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_timeout(Duration::from_secs(3))
    ///     .with_timeout_only(true);
    ///
    /// match client.put_object_with_options(&request, options).await {
    ///     Ok(put_object_result) => {
    ///         println!("Object uploaded successfully: {:?}", put_object_result.etag());
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_object_with_options(
        &self,
        request: &PutObjectRequest,
        options: OperationOptions,
    ) -> Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = transform::from_put_object(request)?;
        self.inner.detect_mime_type(&mut input);
        self.inner
            .observe_upload(&mut input, request.progress.clone());
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_object(output)
    }
}

impl super::Client {
    /// Retrieves an object from the OSS bucket.
    ///
    /// This method sends a GET request to the OSS API to retrieve the specified
    /// object. It takes an `GetObjectRequest` as input and returns a
    /// `Result` containing the `GetObjectResult` or an error implementing
    /// the `std::error::Error` trait.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectRequest` specifying the bucket and key of
    ///   the object to retrieve.
    /// # Returns
    ///
    /// A `Result` containing the `GetObjectResult` if the object was retrieved
    /// successfully, or an error implementing the `std::error::Error` trait
    /// if an error occurred.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{GetObjectRequest, GetObjectResult};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object(&request).await {
    ///     Ok(_result) => {
    ///         // Object retrieved successfully
    ///         println!("Object retrieved successfully");
    ///     }
    ///     Err(err) => {
    ///         // Error occurred while retrieving the object
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_object<'a>(
        &'a self,
        request: &'a GetObjectRequest,
    ) -> impl Future<Output = Result<GetObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_object_with_options(request, OperationOptions::default())
    }

    /// Retrieves an object from the OSS bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::get_object`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectRequest` specifying the bucket and key of
    ///   the object to retrieve.
    /// * `options` - The `OperationOptions` overriding the retry budget, the
    ///   read/write budget and the span of a single attempt.
    ///
    /// # Examples
    ///
    /// The read/write budget judges one stretch with no chunk moving, and the span runs
    /// from the send of the request to the last byte of a body handed out as a stream.
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{GetObjectRequest, GetObjectResult};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(10))
    ///     .with_timeout(Duration::from_secs(60));
    ///
    /// match client.get_object_with_options(&request, options).await {
    ///     Ok(_result) => {
    ///         // Object retrieved successfully
    ///         println!("Object retrieved successfully");
    ///     }
    ///     Err(err) => {
    ///         // Error occurred while retrieving the object
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    ///
    /// A small payload read on the span alone lands in memory: `timeout_only` leaves the
    /// stall clocks out, and the span runs to the last byte of the body.
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::GetObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use alibabacloud_oss_v2::ResponseBody;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("state.json".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_timeout(Duration::from_secs(10))
    ///     .with_timeout_only(true);
    ///
    /// match client.get_object_with_options(&request, options).await {
    ///     Ok(mut result) => {
    ///         let data = ResponseBody::Stream(result.take_body())
    ///             .into_bytes()
    ///             .await
    ///             .expect("the body arrives inside the span");
    ///         println!("{} bytes read into memory", data.len());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_object_with_options(
        &self,
        request: &GetObjectRequest,
        options: OperationOptions,
    ) -> Result<GetObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_object(output)
    }
}

impl super::Client {
    /// Retrieves the metadata of an object in the OSS bucket without returning the content.
    ///
    /// This method sends a HEAD request to the OSS API to retrieve the metadata
    /// of the specified object. It takes a `HeadObjectRequest` as input and returns a
    /// `Result` containing the `HeadObjectResult` or an error implementing
    /// the `std::error::Error` trait.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::head_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `HeadObjectRequest` specifying the bucket and key of
    ///   the object to retrieve metadata for.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `HeadObjectResult` if the metadata was retrieved
    /// successfully, or an error implementing the `std::error::Error` trait
    /// if an error occurred.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{HeadObjectRequest, HeadObjectResult};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = HeadObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.head_object(&request).await {
    ///     Ok(result) => {
    ///         // Metadata retrieved successfully
    ///         println!("Object content length: {:?}", result.content_length());
    ///         println!("Object ETag: {:?}", result.etag());
    ///     }
    ///     Err(err) => {
    ///         // Error occurred while retrieving the metadata
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn head_object<'a>(
        &'a self,
        request: &'a HeadObjectRequest,
    ) -> impl Future<Output = Result<HeadObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.head_object_with_options(request, OperationOptions::default())
    }

    /// Retrieves the metadata of an object in the OSS bucket without returning
    /// the content, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::head_object`], except that the fields set
    /// in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `HeadObjectRequest` specifying the bucket and key of
    ///   the object to retrieve metadata for.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{HeadObjectRequest, HeadObjectResult};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = HeadObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.head_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         // Metadata retrieved successfully
    ///         println!("Object content length: {:?}", result.content_length());
    ///         println!("Object ETag: {:?}", result.etag());
    ///     }
    ///     Err(err) => {
    ///         // Error occurred while retrieving the metadata
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn head_object_with_options(
        &self,
        request: &HeadObjectRequest,
        options: OperationOptions,
    ) -> Result<HeadObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_head_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_head_object(output)
    }
}

impl super::Client {
    /// Deletes an object from the OSS bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_object_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteObjectRequest` containing the necessary
    ///   information for the delete operation.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteObjectResult` if the delete is
    /// successful, or an error if it fails. Note that a successful deletion
    /// returns a 204 status code regardless of whether the object existed.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::DeleteObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_object(&request).await {
    ///     Ok(delete_object_result) => {
    ///         println!("Object deleted successfully: {:?}", delete_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to delete object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_object<'a>(
        &'a self,
        request: &'a DeleteObjectRequest,
    ) -> impl Future<Output = Result<DeleteObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.delete_object_with_options(request, OperationOptions::default())
    }

    /// Deletes an object from the OSS bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::delete_object`], except that the fields set
    /// in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteObjectRequest` containing the necessary
    ///   information for the delete operation.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::DeleteObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_object_with_options(&request, options).await {
    ///     Ok(delete_object_result) => {
    ///         println!("Object deleted successfully: {:?}", delete_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to delete object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_object_with_options(
        &self,
        request: &DeleteObjectRequest,
        options: OperationOptions,
    ) -> Result<DeleteObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_object(output)
    }
}

impl super::Client {
    /// Copies an object from one location to another within the same region.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::copy_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CopyObjectRequest` containing the necessary
    ///   information for the copy operation.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `CopyObjectResult` if the copy is
    /// successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::CopyObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CopyObjectRequest {
    ///     bucket: Some("target-bucket".to_string()),
    ///     key: Some("target-object".to_string()),
    ///     source_bucket: Some("source-bucket".to_string()),
    ///     source_key: Some("source-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.copy_object(&request).await {
    ///     Ok(copy_object_result) => {
    ///         println!("Object copied successfully: {:?}", copy_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to copy object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn copy_object<'a>(
        &'a self,
        request: &'a CopyObjectRequest,
    ) -> impl Future<Output = Result<CopyObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.copy_object_with_options(request, OperationOptions::default())
    }

    /// Copies an object from one location to another within the same region,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::copy_object`], except that the fields set
    /// in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CopyObjectRequest` containing the necessary
    ///   information for the copy operation.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::CopyObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CopyObjectRequest {
    ///     bucket: Some("target-bucket".to_string()),
    ///     key: Some("target-object".to_string()),
    ///     source_bucket: Some("source-bucket".to_string()),
    ///     source_key: Some("source-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.copy_object_with_options(&request, options).await {
    ///     Ok(copy_object_result) => {
    ///         println!("Object copied successfully: {:?}", copy_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to copy object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn copy_object_with_options(
        &self,
        request: &CopyObjectRequest,
        options: OperationOptions,
    ) -> Result<CopyObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_copy_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_copy_object(output)
    }
}

impl super::Client {
    /// Deletes multiple objects from the OSS bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_multiple_objects_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteMultipleObjectsRequest` containing the bucket
    ///   name and object keys to delete.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteMultipleObjectsResult` if the
    /// operation is successful, or a boxed `dyn std::error::Error` if an error
    /// occurs.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{Delete, DeleteMultipleObjectsRequest, ObjectIdentifier};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteMultipleObjectsRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     delete: Some(Delete {
    ///         objects: vec![
    ///             ObjectIdentifier {
    ///                 key: "obj1".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             ObjectIdentifier {
    ///                 key: "obj2".to_string(),
    ///                 ..Default::default()
    ///             },
    ///         ],
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_multiple_objects(&request).await {
    ///     Ok(result) => {
    ///         // handle result
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_multiple_objects<'a>(
        &'a self,
        request: &'a DeleteMultipleObjectsRequest,
    ) -> impl Future<
        Output = Result<DeleteMultipleObjectsResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_multiple_objects_with_options(request, OperationOptions::default())
    }

    /// Deletes multiple objects from the OSS bucket, overriding the per-
    /// operation options.
    ///
    /// Behaves exactly like [`Self::delete_multiple_objects`], except that the
    /// fields set in `options` take precedence over the client configuration
    /// for this single request. Unset fields fall back to the client
    /// configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteMultipleObjectsRequest` containing the bucket
    ///   name and object keys to delete.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{Delete, DeleteMultipleObjectsRequest, ObjectIdentifier};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteMultipleObjectsRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     delete: Some(Delete {
    ///         objects: vec![
    ///             ObjectIdentifier {
    ///                 key: "obj1".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             ObjectIdentifier {
    ///                 key: "obj2".to_string(),
    ///                 ..Default::default()
    ///             },
    ///         ],
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_multiple_objects_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         // handle result
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_multiple_objects_with_options(
        &self,
        request: &DeleteMultipleObjectsRequest,
        options: OperationOptions,
    ) -> Result<DeleteMultipleObjectsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_multiple_objects(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_multiple_objects(output)
    }
}

impl super::Client {
    /// Retrieves the metadata for an object in the OSS bucket.
    ///
    /// This method sends a GET request to the OSS server to retrieve the metadata
    /// for the specified object. It returns a `GetObjectMetaResult` struct
    /// containing the metadata information.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_object_meta_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - A `GetObjectMetaRequest` struct that
    ///   specifies the bucket and key of the object.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `GetObjectMetaResult` on success, or a boxed
    /// `dyn std::error::Error` on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::GetObjectMetaRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectMetaRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_meta(&request).await {
    ///     Ok(result) => {
    ///         println!("Content Length: {:?}", result.content_length());
    ///         println!("ETag: {:?}", result.etag());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_object_meta<'a>(
        &'a self,
        request: &'a GetObjectMetaRequest,
    ) -> impl Future<Output = Result<GetObjectMetaResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_object_meta_with_options(request, OperationOptions::default())
    }

    /// Retrieves the metadata for an object in the OSS bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_object_meta`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - A `GetObjectMetaRequest` struct that
    ///   specifies the bucket and key of the object.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::GetObjectMetaRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectMetaRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_object_meta_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Content Length: {:?}", result.content_length());
    ///         println!("ETag: {:?}", result.etag());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_object_meta_with_options(
        &self,
        request: &GetObjectMetaRequest,
        options: OperationOptions,
    ) -> Result<GetObjectMetaResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_object_meta(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_object_meta(output)
    }
}

impl super::Client {
    /// Appends content to the end of an appendable object, creating the object
    /// when the position is 0.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::append_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `AppendObjectRequest` naming the object, the position to
    ///   write at, and the content to append.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `AppendObjectResult`, whose
    /// `next_position()` is where the following append continues and whose
    /// `hash_crc64_as_u64()` seeds the CRC64 check of the following append, or an
    /// error if the append fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::AppendObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::RequestBody;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let bucket = Some("my-bucket".to_string());
    /// let key = Some("my-appendable-object".to_string());
    ///
    /// // The first append writes at 0 and starts the CRC64 from nothing.
    /// let request = AppendObjectRequest {
    ///     bucket: bucket.clone(),
    ///     key: key.clone(),
    ///     position: Some(0),
    ///     body: Some(RequestBody::from_string("Content of the first part")),
    ///     init_hash_crc64: Some(0),
    ///     ..Default::default()
    /// };
    /// let first = client.append_object(&request).await.unwrap();
    ///
    /// // A following append continues where the previous one stopped, and
    /// // continues the CRC64 the previous one reported.
    /// let request = AppendObjectRequest {
    ///     bucket,
    ///     key,
    ///     position: Some(first.next_position()),
    ///     body: Some(RequestBody::from_string("Content of the second part")),
    ///     init_hash_crc64: Some(first.hash_crc64_as_u64()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.append_object(&request).await {
    ///     Ok(result) => {
    ///         println!("Appended up to position: {:?}", result.next_position());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to append object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn append_object<'a>(
        &'a self,
        request: &'a AppendObjectRequest,
    ) -> impl Future<Output = Result<AppendObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.append_object_with_options(request, OperationOptions::default())
    }

    /// Appends content to the end of an appendable object, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::append_object`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// When `request.init_hash_crc64` is set and the upload CRC64 check is
    /// enabled, the client compares the CRC64 of the whole object it computed
    /// with the one the server states. A mismatch fails the call without
    /// retrying it, since a retry would append the content a second time.
    ///
    /// # Arguments
    ///
    /// * `request` - The `AppendObjectRequest` naming the object, the position to
    ///   write at, and the content to append.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::AppendObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::RequestBody;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = AppendObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-appendable-object".to_string()),
    ///     position: Some(0),
    ///     body: Some(RequestBody::from_string("Content of the first part")),
    ///     init_hash_crc64: Some(0),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.append_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Appended up to position: {:?}", result.next_position());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to append object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn append_object_with_options(
        &self,
        request: &AppendObjectRequest,
        options: OperationOptions,
    ) -> Result<AppendObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = transform::from_append_object(request)?;
        self.inner.detect_mime_type(&mut input);
        let observer = self.inner.observe_append_upload(
            &mut input,
            request.progress.clone(),
            request.init_hash_crc64,
        );
        let output = self.inner.invoke_operation(input, options).await?;
        let result = transform::to_append_object(output)?;

        // The server states the CRC64 of the whole object, which is why the
        // observer started from the value the previous append reported. The
        // comparison happens here rather than as a response handler, so a
        // mismatch is reported once the append is done instead of re-appending.
        if let Some(observer) = observer {
            check_crc64(observer.crc(), result.hash_crc64())?;
        }

        Ok(result)
    }
}

impl super::Client {
    /// Seals an appendable object, which stops further appends to it.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::seal_append_object_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `SealAppendObjectRequest` naming the object and stating
    ///   the length the object has to have.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `SealAppendObjectResult`, whose
    /// `sealed_time()` reports when the object was sealed first, or an error if
    /// the operation fails. A position that differs from the current length of
    /// the object fails with `PositionNotEqualToLength`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::SealAppendObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = SealAppendObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-appendable-object".to_string()),
    ///     position: Some(22),
    ///     ..Default::default()
    /// };
    ///
    /// match client.seal_append_object(&request).await {
    ///     Ok(result) => {
    ///         println!("Object sealed at: {:?}", result.sealed_time());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to seal object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn seal_append_object<'a>(
        &'a self,
        request: &'a SealAppendObjectRequest,
    ) -> impl Future<
        Output = Result<SealAppendObjectResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.seal_append_object_with_options(request, OperationOptions::default())
    }

    /// Seals an appendable object, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::seal_append_object`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `SealAppendObjectRequest` naming the object and stating
    ///   the length the object has to have.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::SealAppendObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = SealAppendObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-appendable-object".to_string()),
    ///     position: Some(22),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.seal_append_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Object sealed at: {:?}", result.sealed_time());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to seal object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn seal_append_object_with_options(
        &self,
        request: &SealAppendObjectRequest,
        options: OperationOptions,
    ) -> Result<SealAppendObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_seal_append_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_seal_append_object(output)
    }

    /// Restores an Archive or Cold Archive object so that it can be read.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::restore_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `RestoreObjectRequest` naming the object and, optionally,
    ///   how long it stays restored and at which priority.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `RestoreObjectResult` if the request is
    /// accepted, or an error if the operation fails. The restore task is
    /// asynchronous, so the object is not readable yet when the call returns; an
    /// object that is already being restored is refused with `RestoreAlreadyInProgress`.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::{RestoreObjectRequest, RestoreRequest, JobParameters};
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = RestoreObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-archive-object".to_string()),
    ///     restore_request: Some(RestoreRequest {
    ///         days: Some(2),
    ///         job_parameters: Some(JobParameters {
    ///             tier: Some("Standard".to_string()),
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.restore_object(&request).await {
    ///     Ok(result) => {
    ///         println!("Restore accepted with status: {}", result.status());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to restore object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn restore_object<'a>(
        &'a self,
        request: &'a RestoreObjectRequest,
    ) -> impl Future<Output = Result<RestoreObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.restore_object_with_options(request, OperationOptions::default())
    }

    /// Restores an Archive or Cold Archive object, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::restore_object`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `RestoreObjectRequest` naming the object and stating the
    ///   restoration task.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::RestoreObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = RestoreObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-archive-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.restore_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Restore accepted with status: {}", result.status());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to restore object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn restore_object_with_options(
        &self,
        request: &RestoreObjectRequest,
        options: OperationOptions,
    ) -> Result<RestoreObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_restore_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_restore_object(output)
    }

    /// Returns a restored object to its frozen state.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::clean_restored_object_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CleanRestoredObjectRequest` naming the object.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `CleanRestoredObjectResult` if the object
    /// was restored and is now frozen again, or an error if the operation fails.
    /// An object that is not in the restored state is refused.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::CleanRestoredObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CleanRestoredObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-archive-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.clean_restored_object(&request).await {
    ///     Ok(result) => {
    ///         println!("Cleaned with status: {}", result.status());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to clean restored object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn clean_restored_object<'a>(
        &'a self,
        request: &'a CleanRestoredObjectRequest,
    ) -> impl Future<
        Output = Result<CleanRestoredObjectResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.clean_restored_object_with_options(request, OperationOptions::default())
    }

    /// Returns a restored object to its frozen state, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::clean_restored_object`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CleanRestoredObjectRequest` naming the object.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::CleanRestoredObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CleanRestoredObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-archive-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.clean_restored_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Cleaned with status: {}", result.status());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to clean restored object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn clean_restored_object_with_options(
        &self,
        request: &CleanRestoredObjectRequest,
        options: OperationOptions,
    ) -> Result<CleanRestoredObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_clean_restored_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_clean_restored_object(output)
    }

    /// Applies a processing instruction to an object and saves the result.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::process_object_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `ProcessObjectRequest` naming the object and carrying the
    ///   instruction.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `ProcessObjectResult`, whose body is the JSON
    /// describing the object the service saved, or an error if the operation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::ProcessObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ProcessObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-image.png".to_string()),
    ///     process: Some("image/resize,w_100|sys/saveas,o_cGFkL2EucG5n,b_bXktYnVja2V0".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.process_object(&request).await {
    ///     Ok(result) => {
    ///         println!("Saved with body: {}", result.body());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to process object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn process_object<'a>(
        &'a self,
        request: &'a ProcessObjectRequest,
    ) -> impl Future<Output = Result<ProcessObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.process_object_with_options(request, OperationOptions::default())
    }

    /// Applies a processing instruction to an object, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::process_object`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `ProcessObjectRequest` naming the object and carrying the
    ///   instruction.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::ProcessObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ProcessObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-image.png".to_string()),
    ///     process: Some("image/resize,w_100|sys/saveas,o_cGFkL2EucG5n,b_bXktYnVja2V0".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.process_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Saved with body: {}", result.body());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to process object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn process_object_with_options(
        &self,
        request: &ProcessObjectRequest,
        options: OperationOptions,
    ) -> Result<ProcessObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_process_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_process_object(output)
    }

    /// Submits a processing instruction to be applied to an object in the
    /// background.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::async_process_object_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `AsyncProcessObjectRequest` naming the object and carrying
    ///   the instruction.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `AsyncProcessObjectResult`, whose body is the
    /// JSON identifying the submitted task, or an error if the operation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::AsyncProcessObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = AsyncProcessObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-video.mp4".to_string()),
    ///     process: Some("video/convert,f_mp4|sys/saveas,o_cGFkL2EubXA0,b_bXktYnVja2V0".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.async_process_object(&request).await {
    ///     Ok(result) => {
    ///         println!("Submitted with body: {}", result.body());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to async process object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn async_process_object<'a>(
        &'a self,
        request: &'a AsyncProcessObjectRequest,
    ) -> impl Future<
        Output = Result<AsyncProcessObjectResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.async_process_object_with_options(request, OperationOptions::default())
    }

    /// Submits a processing instruction to be applied to an object, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::async_process_object`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `AsyncProcessObjectRequest` naming the object and carrying
    ///   the instruction.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_v2::models::AsyncProcessObjectRequest;
    /// # use alibabacloud_oss_v2::client::Client;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = AsyncProcessObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-video.mp4".to_string()),
    ///     process: Some("video/convert,f_mp4|sys/saveas,o_cGFkL2EubXA0,b_bXktYnVja2V0".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.async_process_object_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Submitted with body: {}", result.body());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to async process object: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn async_process_object_with_options(
        &self,
        request: &AsyncProcessObjectRequest,
        options: OperationOptions,
    ) -> Result<AsyncProcessObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_async_process_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_async_process_object(output)
    }
}
