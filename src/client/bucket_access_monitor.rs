//! Client methods for bucket access monitor operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketAccessMonitorRequest, GetBucketAccessMonitorResult, PutBucketAccessMonitorRequest,
    PutBucketAccessMonitorResult,
};
use crate::transform;

impl super::Client {
    /// Turns the access tracking of a bucket on or off. While tracking is on, OSS records
    /// the last access time of every object in the bucket, which is the timestamp the
    /// lifecycle rules that move or expire cold data are built on.
    ///
    /// The status is one of the two spellings `Enabled` or `Disabled`, and the service
    /// compares it case-sensitively. The operation has no Delete counterpart: writing
    /// `Disabled` is how tracking is turned back off, and the times collected while it was
    /// on are what the objects keep. Turning it on starts the collection from that moment,
    /// so the objects accessed earlier carry no time the lifecycle rules can act on.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_access_monitor_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket access monitor request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket access monitor result or an error.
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
    /// #     AccessMonitorConfiguration, PutBucketAccessMonitorRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketAccessMonitorRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     access_monitor_configuration: Some(AccessMonitorConfiguration {
    ///         status: Some("Enabled".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_access_monitor(&request).await {
    ///     Ok(put_bucket_access_monitor_result) => {
    ///         // Handle the put bucket access monitor result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_access_monitor<'a>(
        &'a self,
        request: &'a PutBucketAccessMonitorRequest,
    ) -> impl Future<
        Output = Result<PutBucketAccessMonitorResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_access_monitor_with_options(request, OperationOptions::default())
    }

    /// Turns the access tracking of a bucket on or off, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_bucket_access_monitor`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket access monitor request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     AccessMonitorConfiguration, PutBucketAccessMonitorRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketAccessMonitorRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     access_monitor_configuration: Some(AccessMonitorConfiguration {
    ///         status: Some("Disabled".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_access_monitor_with_options(&request, options).await {
    ///     Ok(put_bucket_access_monitor_result) => {
    ///         // Handle the put bucket access monitor result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_access_monitor_with_options(
        &self,
        request: &PutBucketAccessMonitorRequest,
        options: OperationOptions,
    ) -> Result<PutBucketAccessMonitorResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_access_monitor(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_access_monitor(output)
    }

    /// Queries whether a bucket records the last access time of its objects.
    ///
    /// Every bucket carries the state, so a bucket nobody configured answers with
    /// `Disabled` rather than refusing the way an unset logging or encryption configuration
    /// does. The setting propagates, so a read right after a write can still answer with the
    /// previous status.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_access_monitor_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket access monitor request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket access monitor result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketAccessMonitorRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketAccessMonitorRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_access_monitor(&request).await {
    ///     Ok(get_bucket_access_monitor_result) => {
    ///         let status = get_bucket_access_monitor_result
    ///             .access_monitor_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.status.as_deref());
    ///         println!("tracking is {:?}", status);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_access_monitor<'a>(
        &'a self,
        request: &'a GetBucketAccessMonitorRequest,
    ) -> impl Future<
        Output = Result<GetBucketAccessMonitorResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_access_monitor_with_options(request, OperationOptions::default())
    }

    /// Queries whether a bucket records the last access time of its objects, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_access_monitor`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket access monitor request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketAccessMonitorRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketAccessMonitorRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_access_monitor_with_options(&request, options).await {
    ///     Ok(get_bucket_access_monitor_result) => {
    ///         // Handle the get bucket access monitor result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_access_monitor_with_options(
        &self,
        request: &GetBucketAccessMonitorRequest,
        options: OperationOptions,
    ) -> Result<GetBucketAccessMonitorResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_access_monitor(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_access_monitor(output)
    }
}
