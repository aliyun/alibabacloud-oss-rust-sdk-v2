//! Client methods for service operations.

use crate::OperationOptions;
use crate::models::{ListBucketsRequest, ListBucketsResult};
use crate::transform;

impl super::Client {
    /// Lists the buckets in the OSS service.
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
    pub async fn list_buckets(
        &self,
        request: &ListBucketsRequest,
    ) -> Result<ListBucketsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_buckets(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_list_buckets(output).await
    }
}
