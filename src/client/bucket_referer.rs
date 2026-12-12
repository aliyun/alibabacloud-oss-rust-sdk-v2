//! Client methods for bucket referer operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketRefererRequest, GetBucketRefererResult, PutBucketRefererRequest,
    PutBucketRefererResult,
};
use crate::transform;

impl super::Client {
    /// Configures the hotlink protection of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_referer_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket referer request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket referer result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketRefererRequest, RefererConfiguration, RefererList,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRefererRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     referer_configuration: Some(RefererConfiguration {
    ///         allow_empty_referer: Some(true),
    ///         referer_list: Some(RefererList {
    ///             referers: vec!["http://www.aliyun.com".to_string()],
    ///         }),
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_referer(&request).await {
    ///     Ok(put_bucket_referer_result) => {
    ///         // Handle the put bucket referer result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_referer<'a>(
        &'a self,
        request: &'a PutBucketRefererRequest,
    ) -> impl Future<
        Output = Result<PutBucketRefererResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_referer_with_options(request, OperationOptions::default())
    }

    /// Configures the hotlink protection of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_referer`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket referer request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketRefererRequest, RefererConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRefererRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     referer_configuration: Some(RefererConfiguration::default()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_referer_with_options(&request, options).await {
    ///     Ok(put_bucket_referer_result) => {
    ///         // Handle the put bucket referer result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_referer_with_options(
        &self,
        request: &PutBucketRefererRequest,
        options: OperationOptions,
    ) -> Result<PutBucketRefererResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_referer(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_referer(output)
    }

    /// Reads the hotlink protection configuration of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_referer_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket referer request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket referer result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketRefererRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketRefererRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_referer(&request).await {
    ///     Ok(get_bucket_referer_result) => {
    ///         // Handle the get bucket referer result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_referer<'a>(
        &'a self,
        request: &'a GetBucketRefererRequest,
    ) -> impl Future<
        Output = Result<GetBucketRefererResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_referer_with_options(request, OperationOptions::default())
    }

    /// Reads the hotlink protection configuration of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_referer`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket referer request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketRefererRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketRefererRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_referer_with_options(&request, options).await {
    ///     Ok(get_bucket_referer_result) => {
    ///         // Handle the get bucket referer result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_referer_with_options(
        &self,
        request: &GetBucketRefererRequest,
        options: OperationOptions,
    ) -> Result<GetBucketRefererResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_referer(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_referer(output)
    }
}
