//! Agentic bucket client methods for the agentic bucket Block Public Access operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    DeleteAgenticBucketPublicAccessBlockRequest, DeleteAgenticBucketPublicAccessBlockResult,
    GetAgenticBucketPublicAccessBlockRequest, GetAgenticBucketPublicAccessBlockResult,
    PutAgenticBucketPublicAccessBlockRequest, PutAgenticBucketPublicAccessBlockResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Turns Block Public Access on or off for an agentic bucket. With it on, the resources
    /// that grant access to everyone — a public-read ACL, a policy that names `AllUsers` —
    /// are ignored rather than served.
    ///
    /// The `<PublicAccessBlockConfiguration>` body is required and carries the single flag.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket public access block result or an
    /// error.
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
    /// #     AgenticBucketClient, PutAgenticBucketPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::PublicAccessBlockConfiguration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     public_access_block_configuration: Some(PublicAccessBlockConfiguration {
    ///         block_public_access: Some(true),
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_public_access_block(&request).await {
    ///     Ok(put_agentic_bucket_public_access_block_result) => {
    ///         // Handle the put agentic bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_public_access_block<'a>(
        &'a self,
        request: &'a PutAgenticBucketPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<
            PutAgenticBucketPublicAccessBlockResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.put_agentic_bucket_public_access_block_with_options(
            request,
            OperationOptions::default(),
        )
    }

    /// Turns Block Public Access on or off for an agentic bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_public_access_block`], except that the
    /// fields set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::PublicAccessBlockConfiguration;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     public_access_block_configuration: Some(PublicAccessBlockConfiguration {
    ///         block_public_access: Some(true),
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_agentic_bucket_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(put_agentic_bucket_public_access_block_result) => {
    ///         // Handle the put agentic bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_public_access_block_with_options(
        &self,
        request: &PutAgenticBucketPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>
    {
        let input = transform::from_put_agentic_bucket_public_access_block(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_public_access_block(output)
    }

    /// Reads the Block Public Access configuration of an agentic bucket back from the
    /// `<PublicAccessBlockConfiguration>` document, which the result leaves unset when the
    /// response carries no body.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket public access block result or an
    /// error.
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
    /// #     AgenticBucketClient, GetAgenticBucketPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket_public_access_block(&request).await {
    ///     Ok(get_agentic_bucket_public_access_block_result) => {
    ///         let block_public_access = get_agentic_bucket_public_access_block_result
    ///             .public_access_block_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.block_public_access);
    ///         println!("block public access {:?}", block_public_access);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket_public_access_block<'a>(
        &'a self,
        request: &'a GetAgenticBucketPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<
            GetAgenticBucketPublicAccessBlockResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.get_agentic_bucket_public_access_block_with_options(
            request,
            OperationOptions::default(),
        )
    }

    /// Reads the Block Public Access configuration of an agentic bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket_public_access_block`], except that the
    /// fields set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, GetAgenticBucketPublicAccessBlockRequest,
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
    /// let request = GetAgenticBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .get_agentic_bucket_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(get_agentic_bucket_public_access_block_result) => {
    ///         // Handle the get agentic bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_public_access_block_with_options(
        &self,
        request: &GetAgenticBucketPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>
    {
        let input = transform::from_get_agentic_bucket_public_access_block(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket_public_access_block(output)
    }

    /// Deletes the Block Public Access configuration of an agentic bucket. The request sends
    /// no body, OSS answers with an empty one, and the result carries only the response
    /// status and headers.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_agentic_bucket_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete agentic bucket public access block result or an
    /// error.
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
    /// #     AgenticBucketClient, DeleteAgenticBucketPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = DeleteAgenticBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_agentic_bucket_public_access_block(&request).await {
    ///     Ok(delete_agentic_bucket_public_access_block_result) => {
    ///         // Handle the delete agentic bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_agentic_bucket_public_access_block<'a>(
        &'a self,
        request: &'a DeleteAgenticBucketPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<
            DeleteAgenticBucketPublicAccessBlockResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.delete_agentic_bucket_public_access_block_with_options(
            request,
            OperationOptions::default(),
        )
    }

    /// Deletes the Block Public Access configuration of an agentic bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_agentic_bucket_public_access_block`], except that the
    /// fields set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, DeleteAgenticBucketPublicAccessBlockRequest,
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
    /// let request = DeleteAgenticBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .delete_agentic_bucket_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(delete_agentic_bucket_public_access_block_result) => {
    ///         // Handle the delete agentic bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_agentic_bucket_public_access_block_with_options(
        &self,
        request: &DeleteAgenticBucketPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<DeleteAgenticBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>
    {
        let input = transform::from_delete_agentic_bucket_public_access_block(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_delete_agentic_bucket_public_access_block(output)
    }
}
