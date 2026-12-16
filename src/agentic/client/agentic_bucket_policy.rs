//! Agentic bucket client methods for the agentic bucket policy operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    DeleteAgenticBucketPolicyRequest, DeleteAgenticBucketPolicyResult,
    GetAgenticBucketPolicyRequest, GetAgenticBucketPolicyResult, PutAgenticBucketPolicyRequest,
    PutAgenticBucketPolicyResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Attaches a resource policy to an agentic bucket. The policy is a JSON document that
    /// carries the `Version` and `Statement` elements, is sent verbatim as the request body with
    /// an `application/json` content type, and is required.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_policy_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket policy request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket policy result or an error.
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
    /// #     AgenticBucketClient, PutAgenticBucketPolicyRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketPolicyRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     body: Some(r#"{"Version":"1","Statement":[]}"#.to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_policy(&request).await {
    ///     Ok(put_agentic_bucket_policy_result) => {
    ///         // Handle the put agentic bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_policy<'a>(
        &'a self,
        request: &'a PutAgenticBucketPolicyRequest,
    ) -> impl Future<
        Output = Result<PutAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_agentic_bucket_policy_with_options(request, OperationOptions::default())
    }

    /// Attaches a resource policy to an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_policy`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket policy request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketPolicyRequest,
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
    /// let request = PutAgenticBucketPolicyRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     body: Some(r#"{"Version":"1","Statement":[]}"#.to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_agentic_bucket_policy_with_options(&request, options).await {
    ///     Ok(put_agentic_bucket_policy_result) => {
    ///         // Handle the put agentic bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_policy_with_options(
        &self,
        request: &PutAgenticBucketPolicyRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_agentic_bucket_policy(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_policy(output)
    }

    /// Reads the resource policy of an agentic bucket back as the JSON document that was
    /// written. The body is handed back verbatim, including the elements the SDK does not
    /// model.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_policy_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket policy request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket policy result or an error.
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
    /// #     AgenticBucketClient, GetAgenticBucketPolicyRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketPolicyRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket_policy(&request).await {
    ///     Ok(get_agentic_bucket_policy_result) => {
    ///         let policy = get_agentic_bucket_policy_result.body.as_deref();
    ///         println!("policy document {:?}", policy);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket_policy<'a>(
        &'a self,
        request: &'a GetAgenticBucketPolicyRequest,
    ) -> impl Future<
        Output = Result<GetAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_agentic_bucket_policy_with_options(request, OperationOptions::default())
    }

    /// Reads the resource policy of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket_policy`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket policy request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, GetAgenticBucketPolicyRequest,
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
    /// let request = GetAgenticBucketPolicyRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_agentic_bucket_policy_with_options(&request, options).await {
    ///     Ok(get_agentic_bucket_policy_result) => {
    ///         // Handle the get agentic bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_policy_with_options(
        &self,
        request: &GetAgenticBucketPolicyRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_agentic_bucket_policy(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket_policy(output)
    }

    /// Removes the resource policy attached to an agentic bucket. The request carries only the
    /// `policy` sub-resource and sends no body.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_agentic_bucket_policy_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket policy request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete agentic bucket policy result or an error.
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
    /// #     AgenticBucketClient, DeleteAgenticBucketPolicyRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = DeleteAgenticBucketPolicyRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_agentic_bucket_policy(&request).await {
    ///     Ok(delete_agentic_bucket_policy_result) => {
    ///         // Handle the delete agentic bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_agentic_bucket_policy<'a>(
        &'a self,
        request: &'a DeleteAgenticBucketPolicyRequest,
    ) -> impl Future<
        Output = Result<DeleteAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_agentic_bucket_policy_with_options(request, OperationOptions::default())
    }

    /// Removes the resource policy attached to an agentic bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::delete_agentic_bucket_policy`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket policy request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, DeleteAgenticBucketPolicyRequest,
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
    /// let request = DeleteAgenticBucketPolicyRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_agentic_bucket_policy_with_options(&request, options).await {
    ///     Ok(delete_agentic_bucket_policy_result) => {
    ///         // Handle the delete agentic bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_agentic_bucket_policy_with_options(
        &self,
        request: &DeleteAgenticBucketPolicyRequest,
        options: OperationOptions,
    ) -> Result<DeleteAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_agentic_bucket_policy(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_delete_agentic_bucket_policy(output)
    }
}
