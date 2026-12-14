//! Client methods for bucket tags operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketTagsRequest, DeleteBucketTagsResult, GetBucketTagsRequest, GetBucketTagsResult,
    PutBucketTagsRequest, PutBucketTagsResult,
};
use crate::transform;

impl super::Client {
    /// Adds tags to a bucket, or replaces the tags it already has.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_tags_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket tags request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket tags result or an error.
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
    /// #     PutBucketTagsRequest, Tag, TagSet, Tagging,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketTagsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     tagging: Some(Tagging {
    ///         tag_set: Some(TagSet {
    ///             tags: vec![
    ///                 Tag {
    ///                     key: Some("env".to_string()),
    ///                     value: Some("prod".to_string()),
    ///                 },
    ///                 Tag {
    ///                     key: Some("team".to_string()),
    ///                     value: Some("storage".to_string()),
    ///                 },
    ///             ],
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_tags(&request).await {
    ///     Ok(put_bucket_tags_result) => {
    ///         // Handle the put bucket tags result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_tags<'a>(
        &'a self,
        request: &'a PutBucketTagsRequest,
    ) -> impl Future<Output = Result<PutBucketTagsResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_bucket_tags_with_options(request, OperationOptions::default())
    }

    /// Adds tags to a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_tags`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket tags request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketTagsRequest, Tag, TagSet, Tagging,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// // The second write is the whole set: a tag it leaves out is removed with it.
    /// let request = PutBucketTagsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     tagging: Some(Tagging {
    ///         tag_set: Some(TagSet {
    ///             tags: vec![Tag {
    ///                 key: Some("env".to_string()),
    ///                 value: Some("test".to_string()),
    ///             }],
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_tags_with_options(&request, options).await {
    ///     Ok(put_bucket_tags_result) => {
    ///         // Handle the put bucket tags result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_tags_with_options(
        &self,
        request: &PutBucketTagsRequest,
        options: OperationOptions,
    ) -> Result<PutBucketTagsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_tags(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_tags(output)
    }

    /// Queries the tags of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_tags_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket tags request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket tags result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketTagsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketTagsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_tags(&request).await {
    ///     Ok(get_bucket_tags_result) => {
    ///         // A bucket without tags answers successfully with none to report, so
    ///         // the empty case needs no error handling.
    ///         for tag in get_bucket_tags_result.tags() {
    ///             println!("{:?}={:?}", tag.key, tag.value);
    ///         }
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_tags<'a>(
        &'a self,
        request: &'a GetBucketTagsRequest,
    ) -> impl Future<Output = Result<GetBucketTagsResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_bucket_tags_with_options(request, OperationOptions::default())
    }

    /// Queries the tags of a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_tags`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket tags request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketTagsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketTagsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_tags_with_options(&request, options).await {
    ///     Ok(get_bucket_tags_result) => {
    ///         // Handle the get bucket tags result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_tags_with_options(
        &self,
        request: &GetBucketTagsRequest,
        options: OperationOptions,
    ) -> Result<GetBucketTagsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_tags(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_tags(output)
    }

    /// Deletes the tags configured for a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_tags_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket tags request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete bucket tags result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketTagsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketTagsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket_tags(&request).await {
    ///     Ok(delete_bucket_tags_result) => {
    ///         // Handle the delete bucket tags result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket_tags<'a>(
        &'a self,
        request: &'a DeleteBucketTagsRequest,
    ) -> impl Future<
        Output = Result<DeleteBucketTagsResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_bucket_tags_with_options(request, OperationOptions::default())
    }

    /// Deletes the tags configured for a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::delete_bucket_tags`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket tags request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketTagsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let mut request = DeleteBucketTagsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    /// // The subresource also takes a list, which removes only the keys it names and
    /// // leaves the rest of the tags in place.
    /// request.set_parameter("tagging", "env,team");
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_bucket_tags_with_options(&request, options).await {
    ///     Ok(delete_bucket_tags_result) => {
    ///         // Handle the delete bucket tags result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_tags_with_options(
        &self,
        request: &DeleteBucketTagsRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketTagsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket_tags(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket_tags(output)
    }
}
