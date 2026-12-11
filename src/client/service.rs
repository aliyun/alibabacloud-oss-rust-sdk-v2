//! Client methods for service operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{ListBucketsRequest, ListBucketsResult};
use crate::transform;

impl super::Client {
    /// Lists the buckets in the OSS service.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::list_buckets_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The list buckets request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the list buckets result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListBucketsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListBucketsRequest::default();
    ///
    /// match client.list_buckets(&request).await {
    ///     Ok(list_buckets_result) => {
    ///         // Handle the list buckets result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn list_buckets<'a>(
        &'a self,
        request: &'a ListBucketsRequest,
    ) -> impl Future<Output = Result<ListBucketsResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.list_buckets_with_options(request, OperationOptions::default())
    }

    /// Lists the buckets in the OSS service, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::list_buckets`], except that the fields set
    /// in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The list buckets request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListBucketsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListBucketsRequest::default();
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.list_buckets_with_options(&request, options).await {
    ///     Ok(list_buckets_result) => {
    ///         // Handle the list buckets result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_buckets_with_options(
        &self,
        request: &ListBucketsRequest,
        options: OperationOptions,
    ) -> Result<ListBucketsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_buckets(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_list_buckets(output)
    }
}
