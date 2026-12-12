//! Client methods for region operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DescribeRegionsRequest, DescribeRegionsResult, GetBucketLocationRequest,
    GetBucketLocationResult, GetBucketStatRequest, GetBucketStatResult,
};
use crate::transform;

impl super::Client {
    /// Gets the region in which a bucket is located.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_location_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket location request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket location result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketLocationRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketLocationRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_location(&request).await {
    ///     Ok(get_bucket_location_result) => {
    ///         // Handle the get bucket location result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_location<'a>(
        &'a self,
        request: &'a GetBucketLocationRequest,
    ) -> impl Future<
        Output = Result<GetBucketLocationResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_location_with_options(request, OperationOptions::default())
    }

    /// Gets the region in which a bucket is located, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_location`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket location request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketLocationRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketLocationRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .get_bucket_location_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(get_bucket_location_result) => {
    ///         // Handle the get bucket location result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_location_with_options(
        &self,
        request: &GetBucketLocationRequest,
        options: OperationOptions,
    ) -> Result<GetBucketLocationResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_location(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_location(output)
    }

    /// Gets the storage usage and object counts of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_stat_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket stat request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket stat result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketStatRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketStatRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_stat(&request).await {
    ///     Ok(get_bucket_stat_result) => {
    ///         // Handle the get bucket stat result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_stat<'a>(
        &'a self,
        request: &'a GetBucketStatRequest,
    ) -> impl Future<Output = Result<GetBucketStatResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_bucket_stat_with_options(request, OperationOptions::default())
    }

    /// Gets the storage usage and object counts of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_stat`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket stat request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketStatRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketStatRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_stat_with_options(&request, options).await {
    ///     Ok(get_bucket_stat_result) => {
    ///         // Handle the get bucket stat result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_stat_with_options(
        &self,
        request: &GetBucketStatRequest,
        options: OperationOptions,
    ) -> Result<GetBucketStatResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_stat(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_stat(output)
    }

    /// Lists the regions that OSS exposes to the requester.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::describe_regions_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The describe regions request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the describe regions result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DescribeRegionsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DescribeRegionsRequest::default();
    ///
    /// match client.describe_regions(&request).await {
    ///     Ok(describe_regions_result) => {
    ///         // Handle the describe regions result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn describe_regions<'a>(
        &'a self,
        request: &'a DescribeRegionsRequest,
    ) -> impl Future<
        Output = Result<DescribeRegionsResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.describe_regions_with_options(request, OperationOptions::default())
    }

    /// Lists the regions that OSS exposes to the requester, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::describe_regions`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The describe regions request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DescribeRegionsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DescribeRegionsRequest::default();
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.describe_regions_with_options(&request, options).await {
    ///     Ok(describe_regions_result) => {
    ///         // Handle the describe regions result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn describe_regions_with_options(
        &self,
        request: &DescribeRegionsRequest,
        options: OperationOptions,
    ) -> Result<DescribeRegionsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_describe_regions(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_describe_regions(output)
    }
}
