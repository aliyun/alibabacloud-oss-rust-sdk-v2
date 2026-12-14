//! Client methods for bucket resource group operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketResourceGroupRequest, GetBucketResourceGroupResult, PutBucketResourceGroupRequest,
    PutBucketResourceGroupResult,
};
use crate::transform;

impl super::Client {
    /// Moves a bucket into another resource group. Resource groups divide the resources
    /// of an account into sets that can be authorized and billed together.
    ///
    /// The operation has no Delete counterpart: writing the id of the default resource
    /// group is how a bucket is moved back.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_resource_group_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket resource group request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket resource group result or an error.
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
    /// #     BucketResourceGroupConfiguration, PutBucketResourceGroupRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketResourceGroupRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
    ///         resource_group_id: Some("rg-aekz****".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_resource_group(&request).await {
    ///     Ok(put_bucket_resource_group_result) => {
    ///         // Handle the put bucket resource group result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_resource_group<'a>(
        &'a self,
        request: &'a PutBucketResourceGroupRequest,
    ) -> impl Future<
        Output = Result<PutBucketResourceGroupResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_resource_group_with_options(request, OperationOptions::default())
    }

    /// Moves a bucket into another resource group, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_bucket_resource_group`], except that the fields
    /// set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket resource group request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     BucketResourceGroupConfiguration, PutBucketResourceGroupRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketResourceGroupRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration {
    ///         resource_group_id: Some("rg-aekz****".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_resource_group_with_options(&request, options).await {
    ///     Ok(put_bucket_resource_group_result) => {
    ///         // Handle the put bucket resource group result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_resource_group_with_options(
        &self,
        request: &PutBucketResourceGroupRequest,
        options: OperationOptions,
    ) -> Result<PutBucketResourceGroupResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_resource_group(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_resource_group(output)
    }

    /// Queries the resource group a bucket belongs to.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_resource_group_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket resource group request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket resource group result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketResourceGroupRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketResourceGroupRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_resource_group(&request).await {
    ///     Ok(get_bucket_resource_group_result) => {
    ///         // The bucket belongs to a resource group whether or not anyone moved it,
    ///         // so the read answers with the default one rather than failing the way
    ///         // an unset logging or encryption configuration does.
    ///         let id = get_bucket_resource_group_result
    ///             .bucket_resource_group_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.resource_group_id.as_deref());
    ///         println!("belongs to {:?}", id);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_resource_group<'a>(
        &'a self,
        request: &'a GetBucketResourceGroupRequest,
    ) -> impl Future<
        Output = Result<GetBucketResourceGroupResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_resource_group_with_options(request, OperationOptions::default())
    }

    /// Queries the resource group a bucket belongs to, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::get_bucket_resource_group`], except that the fields
    /// set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket resource group request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketResourceGroupRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketResourceGroupRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_resource_group_with_options(&request, options).await {
    ///     Ok(get_bucket_resource_group_result) => {
    ///         // Handle the get bucket resource group result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_resource_group_with_options(
        &self,
        request: &GetBucketResourceGroupRequest,
        options: OperationOptions,
    ) -> Result<GetBucketResourceGroupResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_resource_group(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_resource_group(output)
    }
}
