//! Client methods for bucket basic operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketRequest, DeleteBucketResult, GetBucketInfoRequest, GetBucketInfoResult,
    ListObjectsV2Request, ListObjectsV2Result, PutBucketRequest, PutBucketResult,
};
use crate::transform;

impl super::Client {
    /// Creates a new bucket (the `PutBucket` operation).
    ///
    /// This method sends a PUT request to create a new bucket with the specified name and properties.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutBucketRequest` containing the bucket name and properties to create.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutBucketResult` if the creation is
    /// successful, or an error if it fails. Note that:
    /// - Bucket names must be globally unique across all users of OSS
    /// - Bucket names must conform to specific naming rules
    /// - Creating a bucket that already exists will return an error
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRequest {
    ///     bucket: Some("my-new-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket(&request).await {
    ///     Ok(put_bucket_result) => {
    ///         println!("Bucket created successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to create bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket<'a>(
        &'a self,
        request: &'a PutBucketRequest,
    ) -> impl Future<Output = Result<PutBucketResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_bucket_with_options(request, OperationOptions::default())
    }

    /// Creates a new bucket (the `PutBucket` operation), overriding the per-
    /// operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutBucketRequest` containing the bucket name and properties to create.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRequest {
    ///     bucket: Some("my-new-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_with_options(&request, options).await {
    ///     Ok(put_bucket_result) => {
    ///         println!("Bucket created successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to create bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_with_options(
        &self,
        request: &PutBucketRequest,
        options: OperationOptions,
    ) -> Result<PutBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket(output)
    }
}

impl super::Client {
    /// Deletes a bucket.
    ///
    /// This method sends a DELETE request to delete a bucket. Only the bucket owner
    /// has permission to delete the bucket. OSS does not allow deleting a non-empty bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteBucketRequest` containing the bucket name to delete.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteBucketResult` if the deletion is
    /// successful, or an error if it fails. Note that:
    /// - If the bucket does not exist, a 404 error will be returned
    /// - If the bucket is not empty, a 409 error will be returned
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketRequest {
    ///     bucket: Some("my-bucket-to-delete".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket(&request).await {
    ///     Ok(delete_bucket_result) => {
    ///         println!("Bucket deleted successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to delete bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket<'a>(
        &'a self,
        request: &'a DeleteBucketRequest,
    ) -> impl Future<Output = Result<DeleteBucketResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.delete_bucket_with_options(request, OperationOptions::default())
    }

    /// Deletes a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_bucket`], except that the fields set
    /// in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteBucketRequest` containing the bucket name to delete.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketRequest {
    ///     bucket: Some("my-bucket-to-delete".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_bucket_with_options(&request, options).await {
    ///     Ok(delete_bucket_result) => {
    ///         println!("Bucket deleted successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to delete bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_with_options(
        &self,
        request: &DeleteBucketRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket(output)
    }
}

impl super::Client {
    /// Retrieves information about a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_info_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketInfoRequest` object containing the bucket
    ///   name.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `GetBucketInfoResult` if successful,
    /// or a boxed `dyn std::error::Error` if an error occurs.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketInfoRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketInfoRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_info(&request).await {
    ///     Ok(bucket_info) => {
    ///         // Handle bucket info
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_info<'a>(
        &'a self,
        request: &'a GetBucketInfoRequest,
    ) -> impl Future<Output = Result<GetBucketInfoResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_bucket_info_with_options(request, OperationOptions::default())
    }

    /// Retrieves information about a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::get_bucket_info`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketInfoRequest` object containing the bucket
    ///   name.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketInfoRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketInfoRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_info_with_options(&request, options).await {
    ///     Ok(bucket_info) => {
    ///         // Handle bucket info
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_info_with_options(
        &self,
        request: &GetBucketInfoRequest,
        options: OperationOptions,
    ) -> Result<GetBucketInfoResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_info(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_info(output)
    }
}

impl super::Client {
    /// Lists objects in a bucket using the ListObjectsV2 API.
    ///
    /// This method sends a GET request to the server with the specified
    /// parameters and headers. It returns a `Result` containing the
    /// deserialized `ListObjectsV2Result` or an error.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::list_objects_v2_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - A `ListObjectsV2Request` struct that contains the request
    ///   parameters.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListObjectsV2Request {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_objects_v2(&request).await {
    ///     Ok(result) => {
    ///         // Handle result
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn list_objects_v2<'a>(
        &'a self,
        request: &'a ListObjectsV2Request,
    ) -> impl Future<Output = Result<ListObjectsV2Result, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.list_objects_v2_with_options(request, OperationOptions::default())
    }

    /// Lists objects in a bucket using the ListObjectsV2 API, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::list_objects_v2`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - A `ListObjectsV2Request` struct that contains the request
    ///   parameters.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListObjectsV2Request {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.list_objects_v2_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         // Handle result
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_objects_v2_with_options(
        &self,
        request: &ListObjectsV2Request,
        options: OperationOptions,
    ) -> Result<ListObjectsV2Result, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_objects_v2(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_list_objects_v2(output)
    }
}
