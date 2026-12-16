//! Agentic bucket client methods for the agentic bucket encryption operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    DeleteAgenticBucketEncryptionRequest, DeleteAgenticBucketEncryptionResult,
    GetAgenticBucketEncryptionRequest, GetAgenticBucketEncryptionResult,
    PutAgenticBucketEncryptionRequest, PutAgenticBucketEncryptionResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Sets the default server-side encryption method of an agentic bucket, which applies
    /// to the objects written to it by default. The rule travels as the
    /// `<ServerSideEncryptionRule>` XML body and is required, and the request carries
    /// the `encryption` sub-resource.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_encryption_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket encryption request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket encryption result or an error.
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
    /// #     AgenticBucketClient, PutAgenticBucketEncryptionRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     ApplyServerSideEncryptionByDefault, ServerSideEncryptionRule,
    /// # };
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketEncryptionRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     server_side_encryption_rule: Some(ServerSideEncryptionRule {
    ///         apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
    ///             sse_algorithm: Some("AES256".to_string()),
    ///             kms_master_key_id: None,
    ///             kms_data_encryption: None,
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_encryption(&request).await {
    ///     Ok(put_agentic_bucket_encryption_result) => {
    ///         // Handle the put agentic bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_encryption<'a>(
        &'a self,
        request: &'a PutAgenticBucketEncryptionRequest,
    ) -> impl Future<
        Output = Result<PutAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_agentic_bucket_encryption_with_options(request, OperationOptions::default())
    }

    /// Sets the default server-side encryption method of an agentic bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_encryption`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket encryption request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketEncryptionRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     ApplyServerSideEncryptionByDefault, ServerSideEncryptionRule,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketEncryptionRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     server_side_encryption_rule: Some(ServerSideEncryptionRule {
    ///         apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
    ///             sse_algorithm: Some("KMS".to_string()),
    ///             kms_master_key_id: Some("key-1".to_string()),
    ///             kms_data_encryption: None,
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_agentic_bucket_encryption_with_options(&request, options).await {
    ///     Ok(put_agentic_bucket_encryption_result) => {
    ///         // Handle the put agentic bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_encryption_with_options(
        &self,
        request: &PutAgenticBucketEncryptionRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_agentic_bucket_encryption(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_encryption(output)
    }

    /// Reads the default server-side encryption method of an agentic bucket back from the
    /// `<ServerSideEncryptionRule>` document, which carries the algorithm and any KMS key the
    /// bucket currently uses.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_encryption_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket encryption request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket encryption result or an error.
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
    /// #     AgenticBucketClient, GetAgenticBucketEncryptionRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketEncryptionRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket_encryption(&request).await {
    ///     Ok(get_agentic_bucket_encryption_result) => {
    ///         let algorithm = get_agentic_bucket_encryption_result
    ///             .server_side_encryption_rule
    ///             .as_ref()
    ///             .and_then(|rule| rule.apply_server_side_encryption_by_default.as_ref())
    ///             .and_then(|by_default| by_default.sse_algorithm.as_deref());
    ///         println!("default encryption {:?}", algorithm);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket_encryption<'a>(
        &'a self,
        request: &'a GetAgenticBucketEncryptionRequest,
    ) -> impl Future<
        Output = Result<GetAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_agentic_bucket_encryption_with_options(request, OperationOptions::default())
    }

    /// Reads the default server-side encryption method of an agentic bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket_encryption`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket encryption request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, GetAgenticBucketEncryptionRequest,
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
    /// let request = GetAgenticBucketEncryptionRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_agentic_bucket_encryption_with_options(&request, options).await {
    ///     Ok(get_agentic_bucket_encryption_result) => {
    ///         // Handle the get agentic bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_encryption_with_options(
        &self,
        request: &GetAgenticBucketEncryptionRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_agentic_bucket_encryption(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket_encryption(output)
    }

    /// Removes the default server-side encryption method of an agentic bucket. Objects
    /// created afterwards are no longer encrypted by it. The request carries the
    /// `encryption` sub-resource and sends no body.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_agentic_bucket_encryption_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket encryption request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete agentic bucket encryption result or an error.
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
    /// #     AgenticBucketClient, DeleteAgenticBucketEncryptionRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = DeleteAgenticBucketEncryptionRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_agentic_bucket_encryption(&request).await {
    ///     Ok(delete_agentic_bucket_encryption_result) => {
    ///         // Handle the delete agentic bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_agentic_bucket_encryption<'a>(
        &'a self,
        request: &'a DeleteAgenticBucketEncryptionRequest,
    ) -> impl Future<
        Output = Result<
            DeleteAgenticBucketEncryptionResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.delete_agentic_bucket_encryption_with_options(request, OperationOptions::default())
    }

    /// Removes the default server-side encryption method of an agentic bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_agentic_bucket_encryption`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket encryption request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, DeleteAgenticBucketEncryptionRequest,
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
    /// let request = DeleteAgenticBucketEncryptionRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_agentic_bucket_encryption_with_options(&request, options).await {
    ///     Ok(delete_agentic_bucket_encryption_result) => {
    ///         // Handle the delete agentic bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_agentic_bucket_encryption_with_options(
        &self,
        request: &DeleteAgenticBucketEncryptionRequest,
        options: OperationOptions,
    ) -> Result<DeleteAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_agentic_bucket_encryption(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_delete_agentic_bucket_encryption(output)
    }
}
