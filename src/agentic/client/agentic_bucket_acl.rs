//! Agentic bucket client methods for the agentic bucket ACL operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    GetAgenticBucketAclRequest, GetAgenticBucketAclResult, PutAgenticBucketAclRequest,
    PutAgenticBucketAclResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Sets the canned ACL of an agentic bucket. The ACL travels in the `x-oss-acl` header,
    /// it is required, and the request has no body.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_acl_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket acl request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket acl result or an error.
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
    /// #     AgenticBucketClient, PutAgenticBucketAclRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketAclRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     acl: Some("private".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_acl(&request).await {
    ///     Ok(put_agentic_bucket_acl_result) => {
    ///         // Handle the put agentic bucket acl result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_acl<'a>(
        &'a self,
        request: &'a PutAgenticBucketAclRequest,
    ) -> impl Future<
        Output = Result<PutAgenticBucketAclResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_agentic_bucket_acl_with_options(request, OperationOptions::default())
    }

    /// Sets the canned ACL of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_acl`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket acl request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, PutAgenticBucketAclRequest,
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
    /// let request = PutAgenticBucketAclRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     acl: Some("public-read".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_agentic_bucket_acl_with_options(&request, options).await {
    ///     Ok(put_agentic_bucket_acl_result) => {
    ///         // Handle the put agentic bucket acl result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_acl_with_options(
        &self,
        request: &PutAgenticBucketAclRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_agentic_bucket_acl(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_acl(output)
    }

    /// Reads the ACL of an agentic bucket back from the `<AccessControlPolicy>` document,
    /// which carries the owner and the grant the bucket currently has.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_acl_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket acl request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket acl result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, GetAgenticBucketAclRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketAclRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket_acl(&request).await {
    ///     Ok(get_agentic_bucket_acl_result) => {
    ///         let grant = get_agentic_bucket_acl_result
    ///             .access_control_policy
    ///             .as_ref()
    ///             .and_then(|policy| policy.access_control_list.as_ref())
    ///             .and_then(|list| list.grant.as_deref());
    ///         println!("granted {:?}", grant);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket_acl<'a>(
        &'a self,
        request: &'a GetAgenticBucketAclRequest,
    ) -> impl Future<
        Output = Result<GetAgenticBucketAclResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_agentic_bucket_acl_with_options(request, OperationOptions::default())
    }

    /// Reads the ACL of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket_acl`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket acl request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, GetAgenticBucketAclRequest};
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
    /// let request = GetAgenticBucketAclRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_agentic_bucket_acl_with_options(&request, options).await {
    ///     Ok(get_agentic_bucket_acl_result) => {
    ///         // Handle the get agentic bucket acl result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_acl_with_options(
        &self,
        request: &GetAgenticBucketAclRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_agentic_bucket_acl(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket_acl(output)
    }
}
