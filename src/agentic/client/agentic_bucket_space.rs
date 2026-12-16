//! Agentic bucket client methods for the bucket space listing operation.

use std::future::Future;

use crate::OperationOptions;
use crate::agentic::models::{ListBucketSpacesRequest, ListBucketSpacesResult};
use crate::agentic::transform;

impl super::AgenticBucketClient {
    /// Lists the bucket spaces of an agentic bucket. The request addresses the agentic bucket by
    /// its short name, which is required, through the `bucketSpace` sub-resource, and the
    /// `prefix`, `start_after`, `max_keys` and `continuation_token` fields narrow or page the
    /// listing. A page says whether another follows through `is_truncated` and
    /// `next_continuation_token`; [`Self::paginator`] follows the cursor for you.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::list_bucket_spaces_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The list bucket spaces request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the list bucket spaces result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListBucketSpacesRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::new(&config).unwrap();
    ///
    /// let request = ListBucketSpacesRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     prefix: Some("space-".to_string()),
    ///     max_keys: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_bucket_spaces(&request).await {
    ///     Ok(list_bucket_spaces_result) => {
    ///         println!("listing spaces under {}", list_bucket_spaces_result.prefix());
    ///         for space in list_bucket_spaces_result.bucket_spaces() {
    ///             println!("{}", space.name.as_deref().unwrap_or(""));
    ///         }
    ///         println!("more pages: {}", list_bucket_spaces_result.is_truncated());
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn list_bucket_spaces<'a>(
        &'a self,
        request: &'a ListBucketSpacesRequest,
    ) -> impl Future<
        Output = Result<ListBucketSpacesResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.list_bucket_spaces_with_options(request, OperationOptions::default())
    }

    /// Lists the bucket spaces of an agentic bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::list_bucket_spaces`], except that the fields set in `options`
    /// take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The list bucket spaces request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::agentic::{AgenticBucketClient, ListBucketSpacesRequest};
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
    /// let request = ListBucketSpacesRequest {
    ///     bucket: Some("example-agentic".to_string()),
    ///     prefix: Some("space-".to_string()),
    ///     max_keys: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.list_bucket_spaces_with_options(&request, options).await {
    ///     Ok(list_bucket_spaces_result) => {
    ///         // Handle the list bucket spaces result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_bucket_spaces_with_options(
        &self,
        request: &ListBucketSpacesRequest,
        options: OperationOptions,
    ) -> Result<ListBucketSpacesResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_bucket_spaces(request)?;
        let output = self.client.invoke_operation(&input, options).await?;
        transform::to_list_bucket_spaces(output)
    }
}
