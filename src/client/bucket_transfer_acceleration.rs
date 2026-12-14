//! Client methods for bucket transfer acceleration operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketTransferAccelerationRequest, GetBucketTransferAccelerationResult,
    PutBucketTransferAccelerationRequest, PutBucketTransferAccelerationResult,
};
use crate::transform;

impl super::Client {
    /// Turns transfer acceleration on or off for a bucket. With the setting on, requests
    /// to the bucket can be served through the acceleration endpoint, which routes them
    /// over the accelerated path instead of the region endpoint and pays off when data
    /// travels a long geographical distance or is large enough for that route to matter.
    ///
    /// The operation has no Delete counterpart: writing `false` is how the setting is
    /// turned back off.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_transfer_acceleration_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket transfer acceleration request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket transfer acceleration result or an error.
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
    /// #     PutBucketTransferAccelerationRequest, TransferAccelerationConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketTransferAccelerationRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     transfer_acceleration_configuration: Some(TransferAccelerationConfiguration {
    ///         enabled: Some(true),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_transfer_acceleration(&request).await {
    ///     Ok(put_bucket_transfer_acceleration_result) => {
    ///         // Handle the put bucket transfer acceleration result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_transfer_acceleration<'a>(
        &'a self,
        request: &'a PutBucketTransferAccelerationRequest,
    ) -> impl Future<
        Output = Result<
            PutBucketTransferAccelerationResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.put_bucket_transfer_acceleration_with_options(request, OperationOptions::default())
    }

    /// Turns transfer acceleration on or off for a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_bucket_transfer_acceleration`], except that the
    /// fields set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket transfer acceleration request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketTransferAccelerationRequest, TransferAccelerationConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketTransferAccelerationRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     transfer_acceleration_configuration: Some(TransferAccelerationConfiguration {
    ///         enabled: Some(false),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_bucket_transfer_acceleration_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(put_bucket_transfer_acceleration_result) => {
    ///         // Handle the put bucket transfer acceleration result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_transfer_acceleration_with_options(
        &self,
        request: &PutBucketTransferAccelerationRequest,
        options: OperationOptions,
    ) -> Result<PutBucketTransferAccelerationResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_transfer_acceleration(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_transfer_acceleration(output)
    }

    /// Queries whether a bucket is served through the acceleration endpoint.
    ///
    /// A bucket that never carried the container answers with
    /// `NoSuchTransferAccelerationConfiguration`, the way an unset logging or encryption
    /// configuration does.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_transfer_acceleration_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket transfer acceleration request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket transfer acceleration result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketTransferAccelerationRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketTransferAccelerationRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_transfer_acceleration(&request).await {
    ///     Ok(get_bucket_transfer_acceleration_result) => {
    ///         // Handle the get bucket transfer acceleration result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_transfer_acceleration<'a>(
        &'a self,
        request: &'a GetBucketTransferAccelerationRequest,
    ) -> impl Future<
        Output = Result<
            GetBucketTransferAccelerationResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.get_bucket_transfer_acceleration_with_options(request, OperationOptions::default())
    }

    /// Queries whether a bucket is served through the acceleration endpoint, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_transfer_acceleration`], except that the
    /// fields set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket transfer acceleration request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketTransferAccelerationRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketTransferAccelerationRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .get_bucket_transfer_acceleration_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(get_bucket_transfer_acceleration_result) => {
    ///         // Handle the get bucket transfer acceleration result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_transfer_acceleration_with_options(
        &self,
        request: &GetBucketTransferAccelerationRequest,
        options: OperationOptions,
    ) -> Result<GetBucketTransferAccelerationResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_transfer_acceleration(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_transfer_acceleration(output)
    }
}
