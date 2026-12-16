//! Agentic bucket client methods for the agentic bucket lifecycle operations.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{
    CreateAgenticBucketRequest, CreateAgenticBucketResult, DeleteAgenticBucketRequest,
    DeleteAgenticBucketResult, GetAgenticBucketRequest, GetAgenticBucketResult,
    ListAgenticBucketsRequest, ListAgenticBucketsResult, PutAgenticBucketStatusRequest,
    PutAgenticBucketStatusResult,
};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Creates an agentic bucket, the resource that issues bucket spaces and carries their
    /// shared configuration. The body is optional: with no storage class or data redundancy
    /// type the bucket takes the service defaults.
    ///
    /// The request names the bucket by its short form, which this client expands to
    /// `{bucket}-{account_id}-{region}-ab-apsr`.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::create_agentic_bucket_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The create agentic bucket request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the create agentic bucket result or an error.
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
    /// #     AgenticBucketClient, CreateAgenticBucketConfiguration, CreateAgenticBucketRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = CreateAgenticBucketRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     create_agentic_bucket_configuration: Some(CreateAgenticBucketConfiguration {
    ///         storage_class: Some("Standard".to_string()),
    ///         data_redundancy_type: Some("LRS".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.create_agentic_bucket(&request).await {
    ///     Ok(create_agentic_bucket_result) => {
    ///         // Handle the create agentic bucket result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn create_agentic_bucket<'a>(
        &'a self,
        request: &'a CreateAgenticBucketRequest,
    ) -> impl Future<
        Output = Result<CreateAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.create_agentic_bucket_with_options(request, OperationOptions::default())
    }

    /// Creates an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::create_agentic_bucket`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The create agentic bucket request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, CreateAgenticBucketRequest,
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
    /// let request = CreateAgenticBucketRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.create_agentic_bucket_with_options(&request, options).await {
    ///     Ok(create_agentic_bucket_result) => {
    ///         // Handle the create agentic bucket result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn create_agentic_bucket_with_options(
        &self,
        request: &CreateAgenticBucketRequest,
        options: OperationOptions,
    ) -> Result<CreateAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_create_agentic_bucket(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_create_agentic_bucket(output)
    }

    /// Deletes an agentic bucket. A bucket that is still enabled, or whose release has not
    /// finished, is refused.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_agentic_bucket_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete agentic bucket result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, DeleteAgenticBucketRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = DeleteAgenticBucketRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_agentic_bucket(&request).await {
    ///     Ok(delete_agentic_bucket_result) => {
    ///         // Handle the delete agentic bucket result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_agentic_bucket<'a>(
        &'a self,
        request: &'a DeleteAgenticBucketRequest,
    ) -> impl Future<
        Output = Result<DeleteAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_agentic_bucket_with_options(request, OperationOptions::default())
    }

    /// Deletes an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_agentic_bucket`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete agentic bucket request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, DeleteAgenticBucketRequest};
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
    /// let request = DeleteAgenticBucketRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_agentic_bucket_with_options(&request, options).await {
    ///     Ok(delete_agentic_bucket_result) => {
    ///         // Handle the delete agentic bucket result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_agentic_bucket_with_options(
        &self,
        request: &DeleteAgenticBucketRequest,
        options: OperationOptions,
    ) -> Result<DeleteAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_agentic_bucket(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_delete_agentic_bucket(output)
    }

    /// Reads the configuration of an agentic bucket: the physical name it expanded to,
    /// its region, storage class, redundancy, access settings and status.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_agentic_bucket_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get agentic bucket result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, GetAgenticBucketRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = GetAgenticBucketRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_agentic_bucket(&request).await {
    ///     Ok(get_agentic_bucket_result) => {
    ///         let name = get_agentic_bucket_result
    ///             .agentic_bucket_info
    ///             .as_ref()
    ///             .and_then(|info| info.name.as_deref());
    ///         println!("physical name is {:?}", name);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_agentic_bucket<'a>(
        &'a self,
        request: &'a GetAgenticBucketRequest,
    ) -> impl Future<
        Output = Result<GetAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_agentic_bucket_with_options(request, OperationOptions::default())
    }

    /// Reads the configuration of an agentic bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::get_agentic_bucket`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get agentic bucket request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, GetAgenticBucketRequest};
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
    /// let request = GetAgenticBucketRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_agentic_bucket_with_options(&request, options).await {
    ///     Ok(get_agentic_bucket_result) => {
    ///         // Handle the get agentic bucket result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_agentic_bucket_with_options(
        &self,
        request: &GetAgenticBucketRequest,
        options: OperationOptions,
    ) -> Result<GetAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_agentic_bucket(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_get_agentic_bucket(output)
    }

    /// Sets the status of an agentic bucket, which takes it out of service before it is
    /// deleted. The status container is required, and an empty one serializes to a body
    /// that carries no status.
    ///
    /// The change is asynchronous: the bucket keeps serving until the new status has
    /// settled, and a read right after the write can still report the previous one.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_agentic_bucket_status_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket status request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put agentic bucket status result or an error.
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
    /// #     AgenticBucketClient, AgenticBucketStatus, PutAgenticBucketStatusRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = PutAgenticBucketStatusRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     agentic_bucket_status: Some(AgenticBucketStatus {
    ///         status: Some("Disabled".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_agentic_bucket_status(&request).await {
    ///     Ok(put_agentic_bucket_status_result) => {
    ///         // Handle the put agentic bucket status result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_agentic_bucket_status<'a>(
        &'a self,
        request: &'a PutAgenticBucketStatusRequest,
    ) -> impl Future<
        Output = Result<PutAgenticBucketStatusResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_agentic_bucket_status_with_options(request, OperationOptions::default())
    }

    /// Sets the status of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_agentic_bucket_status`], except that the fields
    /// set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put agentic bucket status request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{
    /// #     AgenticBucketClient, AgenticBucketStatus, PutAgenticBucketStatusRequest,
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
    /// let request = PutAgenticBucketStatusRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     agentic_bucket_status: Some(AgenticBucketStatus {
    ///         status: Some("Enabled".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_agentic_bucket_status_with_options(&request, options).await {
    ///     Ok(put_agentic_bucket_status_result) => {
    ///         // Handle the put agentic bucket status result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_agentic_bucket_status_with_options(
        &self,
        request: &PutAgenticBucketStatusRequest,
        options: OperationOptions,
    ) -> Result<PutAgenticBucketStatusResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_agentic_bucket_status(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_put_agentic_bucket_status(output)
    }

    /// Lists the agentic buckets of the account the client is configured with. The
    /// operation addresses no bucket; the list is the account's own, scoped to the
    /// region in the configuration.
    ///
    /// A page is cut at `max_keys` and ends where `is_truncated` says there is more;
    /// [`Self::paginator`] follows the cursor for you.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::list_agentic_buckets_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The list agentic buckets request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the list agentic buckets result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListAgenticBucketsRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = ListAgenticBucketsRequest {
    ///     max_keys: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_agentic_buckets(&request).await {
    ///     Ok(list_agentic_buckets_result) => {
    ///         for bucket in list_agentic_buckets_result.agentic_buckets() {
    ///             println!("{}", bucket.name.as_deref().unwrap_or(""));
    ///         }
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn list_agentic_buckets<'a>(
        &'a self,
        request: &'a ListAgenticBucketsRequest,
    ) -> impl Future<
        Output = Result<ListAgenticBucketsResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.list_agentic_buckets_with_options(request, OperationOptions::default())
    }

    /// Lists the agentic buckets of the account, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::list_agentic_buckets`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The list agentic buckets request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListAgenticBucketsRequest};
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
    /// let request = ListAgenticBucketsRequest {
    ///     max_keys: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.list_agentic_buckets_with_options(&request, options).await {
    ///     Ok(list_agentic_buckets_result) => {
    ///         // Handle the list agentic buckets result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_agentic_buckets_with_options(
        &self,
        request: &ListAgenticBucketsRequest,
        options: OperationOptions,
    ) -> Result<ListAgenticBucketsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_agentic_buckets(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_list_agentic_buckets(output)
    }
}
