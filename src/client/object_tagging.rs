//! Client methods for object tagging operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteObjectTaggingRequest, DeleteObjectTaggingResult, GetObjectTaggingRequest,
    GetObjectTaggingResult, PutObjectTaggingRequest, PutObjectTaggingResult,
};
use crate::transform;

impl super::Client {
    /// Configures the tags of an object, replacing the tags it already carries.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_object_tagging_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectTaggingRequest` naming the object and holding
    ///   the `Tagging` body, which is required.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutObjectTaggingResult` if the request
    /// is successful, or an error if the operation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutObjectTaggingRequest, Tag, TagSet, Tagging,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectTaggingRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     tagging: Some(Tagging {
    ///         tag_set: Some(TagSet {
    ///             tags: vec![Tag {
    ///                 key: Some("k1".to_string()),
    ///                 value: Some("v1".to_string()),
    ///             }],
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_object_tagging(&request).await {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to put object tagging: {}", error),
    /// }
    /// # })
    /// ```
    pub fn put_object_tagging<'a>(
        &'a self,
        request: &'a PutObjectTaggingRequest,
    ) -> impl Future<
        Output = Result<PutObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_object_tagging_with_options(request, OperationOptions::default())
    }

    /// Configures the tags of an object, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_object_tagging`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectTaggingRequest` naming the object and holding
    ///   the tags.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{PutObjectTaggingRequest, Tagging};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectTaggingRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     tagging: Some(Tagging::default()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_object_tagging_with_options(&request, options).await {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to put object tagging: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn put_object_tagging_with_options(
        &self,
        request: &PutObjectTaggingRequest,
        options: OperationOptions,
    ) -> Result<PutObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_object_tagging(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_object_tagging(output)
    }

    /// Reads the tags of an object.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_object_tagging_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectTaggingRequest` naming the object and,
    ///   optionally, its version.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `GetObjectTaggingResult` if the request
    /// is successful, or an error if the operation fails. An object without tags
    /// is reported with an empty tag list.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetObjectTaggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectTaggingRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_tagging(&request).await {
    ///     Ok(result) => {
    ///         for tag in result.tags() {
    ///             println!("{:?}={:?}", tag.key, tag.value);
    ///         }
    ///     }
    ///     Err(error) => eprintln!("Failed to get object tagging: {}", error),
    /// }
    /// # })
    /// ```
    pub fn get_object_tagging<'a>(
        &'a self,
        request: &'a GetObjectTaggingRequest,
    ) -> impl Future<
        Output = Result<GetObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_object_tagging_with_options(request, OperationOptions::default())
    }

    /// Reads the tags of an object, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_object_tagging`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectTaggingRequest` naming the object.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetObjectTaggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectTaggingRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_object_tagging_with_options(&request, options).await {
    ///     Ok(result) => println!("tags: {}", result.tags().len()),
    ///     Err(error) => eprintln!("Failed to get object tagging: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn get_object_tagging_with_options(
        &self,
        request: &GetObjectTaggingRequest,
        options: OperationOptions,
    ) -> Result<GetObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_object_tagging(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_object_tagging(output)
    }

    /// Removes every tag from an object.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_object_tagging_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteObjectTaggingRequest` naming the object and,
    ///   optionally, its version.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteObjectTaggingResult` if the
    /// request is successful, or an error if the operation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectTaggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteObjectTaggingRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_object_tagging(&request).await {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to delete object tagging: {}", error),
    /// }
    /// # })
    /// ```
    pub fn delete_object_tagging<'a>(
        &'a self,
        request: &'a DeleteObjectTaggingRequest,
    ) -> impl Future<
        Output = Result<DeleteObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_object_tagging_with_options(request, OperationOptions::default())
    }

    /// Removes every tag from an object, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_object_tagging`], except that the
    /// fields set in `options` take precedence over the client configuration for
    /// this single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteObjectTaggingRequest` naming the object.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectTaggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteObjectTaggingRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_object_tagging_with_options(&request, options).await {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to delete object tagging: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn delete_object_tagging_with_options(
        &self,
        request: &DeleteObjectTaggingRequest,
        options: OperationOptions,
    ) -> Result<DeleteObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_object_tagging(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_object_tagging(output)
    }
}
