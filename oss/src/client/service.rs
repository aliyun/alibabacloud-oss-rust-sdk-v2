//! Client methods for service operations.

use crate::client::BodyDataReader;
use crate::models::{ListBucketsRequest, ListBucketsResult};
use crate::utils::{modify_request, update_content_md5};
use crate::{OperationInput, OperationOptions};
use std::collections::HashMap;
use urlencoding;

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
        let mut input = OperationInput {
            op_name: "ListBuckets".to_string(),
            method: http::Method::GET,
            parameters: HashMap::new(),
            headers: [("Content-Type", "application/octet-stream")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Default::default()
        };

        // Set encoding-type=url by default
        input
            .parameters
            .insert("encoding-type".to_string(), "url".to_string());

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_md5],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let body_bytes = output.get_all_data().await?;
        let body_data = String::from_utf8_lossy(&body_bytes).into_owned();
        let mut result: ListBucketsResult = quick_xml::de::from_str(&body_data)?;

        result.update_result(&output);

        // Decode prefix after XML deserialization
        if let Some(ref mut prefix) = result.prefix {
            *prefix = urlencoding::decode(prefix)
                .unwrap_or_else(|_| std::borrow::Cow::Borrowed(prefix))
                .to_string();
        }

        Ok(result)
    }
}
