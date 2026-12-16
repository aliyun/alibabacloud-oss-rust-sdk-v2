//! Agentic bucket client methods for the agentic bucket storage quota operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    DeleteAgenticBucketStorageQuotaRequest, DeleteAgenticBucketStorageQuotaResult,
    GetAgenticBucketStorageQuotaRequest, GetAgenticBucketStorageQuotaResult,
    PutAgenticBucketStorageQuotaRequest, PutAgenticBucketStorageQuotaResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Sets the default storage quota applied to new bucket spaces of an agentic bucket.
    /// The configuration travels as the `<QuotaConfiguration>` XML body and is required;
    /// its `CurrentUsage` field is read-only and is skipped when the body is serialized.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_storage_quota_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket storage quota request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket storage quota result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketStorageQuotaRequest, QuotaConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketStorageQuotaRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     quota_configuration: Some(QuotaConfiguration {
    ///         storage_quota: Some(1024 * 1024 * 1024),
    ///         mode: Some("Strict".to_string()),
    ///         current_usage: None,
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_storage_quota(&request).await {
    ///     Ok(put_agentic_bucket_storage_quota_result) => {
    ///         // Handle the put agentic bucket storage quota result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_storage_quota<'a>(
        &'a self,
        request: &'a PutAgenticBucketStorageQuotaRequest,
    ) -> impl Future<
        Output = Result<
            PutAgenticBucketStorageQuotaResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.put_agentic_bucket_storage_quota_with_options(request, OperationOptions::default())
    }

    /// Sets the default storage quota applied to new bucket spaces of an agentic bucket,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_storage_quota`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket storage quota request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketStorageQuotaRequest, QuotaConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketStorageQuotaRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     quota_configuration: Some(QuotaConfiguration {
    ///         storage_quota: Some(1024 * 1024 * 1024),
    ///         mode: Some("Warning".to_string()),
    ///         current_usage: None,
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_agentic_bucket_storage_quota_with_options(&request, options).await {
    ///     Ok(put_agentic_bucket_storage_quota_result) => {
    ///         // Handle the put agentic bucket storage quota result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_storage_quota_with_options(
        &self,
        request: &PutAgenticBucketStorageQuotaRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketStorageQuotaResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_agentic_bucket_storage_quota(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_storage_quota(output)
    }

    /// Reads the default storage quota of an agentic bucket back from the `<QuotaConfiguration>`
    /// document, which carries the capacity, the enforcement mode, and the usage the service last
    /// reported.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_storage_quota_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket storage quota request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket storage quota result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, GetAgenticBucketStorageQuotaRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketStorageQuotaRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket_storage_quota(&request).await {
    ///     Ok(get_agentic_bucket_storage_quota_result) => {
    ///         let usage = get_agentic_bucket_storage_quota_result
    ///             .quota_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.current_usage);
    ///         println!("current usage {:?} bytes", usage);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket_storage_quota<'a>(
        &'a self,
        request: &'a GetAgenticBucketStorageQuotaRequest,
    ) -> impl Future<
        Output = Result<
            GetAgenticBucketStorageQuotaResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.get_agentic_bucket_storage_quota_with_options(request, OperationOptions::default())
    }

    /// Reads the default storage quota of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket_storage_quota`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket storage quota request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, GetAgenticBucketStorageQuotaRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketStorageQuotaRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_agentic_bucket_storage_quota_with_options(&request, options).await {
    ///     Ok(get_agentic_bucket_storage_quota_result) => {
    ///         // Handle the get agentic bucket storage quota result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_storage_quota_with_options(
        &self,
        request: &GetAgenticBucketStorageQuotaRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketStorageQuotaResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_agentic_bucket_storage_quota(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket_storage_quota(output)
    }

    /// Removes the default storage quota of an agentic bucket. New bucket spaces are no
    /// longer limited by it. The request carries the `quota` sub-resource and sends no
    /// body.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_agentic_bucket_storage_quota_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket storage quota request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete agentic bucket storage quota result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, DeleteAgenticBucketStorageQuotaRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = DeleteAgenticBucketStorageQuotaRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_agentic_bucket_storage_quota(&request).await {
    ///     Ok(delete_agentic_bucket_storage_quota_result) => {
    ///         // Handle the delete agentic bucket storage quota result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_agentic_bucket_storage_quota<'a>(
        &'a self,
        request: &'a DeleteAgenticBucketStorageQuotaRequest,
    ) -> impl Future<
        Output = Result<
            DeleteAgenticBucketStorageQuotaResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.delete_agentic_bucket_storage_quota_with_options(request, OperationOptions::default())
    }

    /// Removes the default storage quota of an agentic bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::delete_agentic_bucket_storage_quota`], except that the fields
    /// set in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket storage quota request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, DeleteAgenticBucketStorageQuotaRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = DeleteAgenticBucketStorageQuotaRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_agentic_bucket_storage_quota_with_options(&request, options).await {
    ///     Ok(delete_agentic_bucket_storage_quota_result) => {
    ///         // Handle the delete agentic bucket storage quota result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_agentic_bucket_storage_quota_with_options(
        &self,
        request: &DeleteAgenticBucketStorageQuotaRequest,
        options: OperationOptions,
    ) -> Result<DeleteAgenticBucketStorageQuotaResult, Box<dyn std::error::Error + Send + Sync>>
    {
        let input = transform::from_delete_agentic_bucket_storage_quota(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_delete_agentic_bucket_storage_quota(output)
    }
}
