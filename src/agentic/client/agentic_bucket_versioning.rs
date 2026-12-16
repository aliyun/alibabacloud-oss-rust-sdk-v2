//! Agentic bucket client methods for the agentic bucket versioning operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    GetAgenticBucketVersioningRequest, GetAgenticBucketVersioningResult,
    PutAgenticBucketVersioningRequest, PutAgenticBucketVersioningResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Sets the versioning state of an agentic bucket. The `<VersioningConfiguration>`
    /// body is required, and the group has no Delete operation: writing `Suspended`
    /// turns versioning off.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_versioning_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket versioning request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket versioning result or an error.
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
    /// #     AgenticBucketClient, PutAgenticBucketVersioningRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::VersioningConfiguration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketVersioningRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     versioning_configuration: Some(VersioningConfiguration {
    ///         status: Some("Enabled".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_versioning(&request).await {
    ///     Ok(put_agentic_bucket_versioning_result) => {
    ///         // Handle the put agentic bucket versioning result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_versioning<'a>(
        &'a self,
        request: &'a PutAgenticBucketVersioningRequest,
    ) -> impl Future<
        Output = Result<PutAgenticBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_agentic_bucket_versioning_with_options(request, OperationOptions::default())
    }

    /// Sets the versioning state of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_versioning`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket versioning request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketVersioningRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::VersioningConfiguration;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketVersioningRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     versioning_configuration: Some(VersioningConfiguration {
    ///         status: Some("Suspended".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_agentic_bucket_versioning_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(put_agentic_bucket_versioning_result) => {
    ///         // Handle the put agentic bucket versioning result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_versioning_with_options(
        &self,
        request: &PutAgenticBucketVersioningRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_agentic_bucket_versioning(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_versioning(output)
    }

    /// Reads the versioning state of an agentic bucket back from the
    /// `<VersioningConfiguration>` document, which the result leaves unset when the response
    /// carries no body.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_versioning_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket versioning request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket versioning result or an error.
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
    /// #     AgenticBucketClient, GetAgenticBucketVersioningRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketVersioningRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket_versioning(&request).await {
    ///     Ok(get_agentic_bucket_versioning_result) => {
    ///         let status = get_agentic_bucket_versioning_result
    ///             .versioning_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.status.as_deref());
    ///         println!("versioning {:?}", status);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket_versioning<'a>(
        &'a self,
        request: &'a GetAgenticBucketVersioningRequest,
    ) -> impl Future<
        Output = Result<GetAgenticBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_agentic_bucket_versioning_with_options(request, OperationOptions::default())
    }

    /// Reads the versioning state of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket_versioning`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket versioning request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, GetAgenticBucketVersioningRequest,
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
    /// let request = GetAgenticBucketVersioningRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .get_agentic_bucket_versioning_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(get_agentic_bucket_versioning_result) => {
    ///         // Handle the get agentic bucket versioning result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_versioning_with_options(
        &self,
        request: &GetAgenticBucketVersioningRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_agentic_bucket_versioning(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket_versioning(output)
    }
}
