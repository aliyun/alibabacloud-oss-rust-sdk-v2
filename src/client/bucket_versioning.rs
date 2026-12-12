//! Client methods for bucket versioning operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketVersioningRequest, GetBucketVersioningResult, ListObjectVersionsRequest,
    ListObjectVersionsResult, PutBucketVersioningRequest, PutBucketVersioningResult,
};
use crate::transform;

impl super::Client {
    /// Enables or suspends versioning on a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_versioning_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutBucketVersioningRequest` naming the bucket and holding
    ///   the `VersioningConfiguration` body, which is required.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutBucketVersioningResult` if the request
    /// is successful, or an error if the operation fails. The new state is not
    /// readable the moment the response arrives, so a following
    /// `GetBucketVersioning` may still report the previous state.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketVersioningRequest, VersioningConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketVersioningRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     versioning_configuration: Some(VersioningConfiguration {
    ///         status: Some("Enabled".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_versioning(&request).await {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to put bucket versioning: {}", error),
    /// }
    /// # })
    /// ```
    pub fn put_bucket_versioning<'a>(
        &'a self,
        request: &'a PutBucketVersioningRequest,
    ) -> impl Future<
        Output = Result<PutBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_versioning_with_options(request, OperationOptions::default())
    }

    /// Enables or suspends versioning on a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_bucket_versioning`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutBucketVersioningRequest` naming the bucket and holding
    ///   the state to configure.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketVersioningRequest, VersioningConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketVersioningRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     versioning_configuration: Some(VersioningConfiguration {
    ///         status: Some("Suspended".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_bucket_versioning_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to put bucket versioning: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_versioning_with_options(
        &self,
        request: &PutBucketVersioningRequest,
        options: OperationOptions,
    ) -> Result<PutBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_versioning(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_versioning(output)
    }

    /// Reads the versioning state of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_versioning_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketVersioningRequest` naming the bucket.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `GetBucketVersioningResult` if the request
    /// is successful, or an error if the operation fails. A bucket on which
    /// versioning was never configured reports an empty state.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketVersioningRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketVersioningRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_versioning(&request).await {
    ///     Ok(result) => println!("versioning: {}", result.versioning_status()),
    ///     Err(error) => eprintln!("Failed to get bucket versioning: {}", error),
    /// }
    /// # })
    /// ```
    pub fn get_bucket_versioning<'a>(
        &'a self,
        request: &'a GetBucketVersioningRequest,
    ) -> impl Future<
        Output = Result<GetBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_versioning_with_options(request, OperationOptions::default())
    }

    /// Reads the versioning state of a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::get_bucket_versioning`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketVersioningRequest` naming the bucket.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketVersioningRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketVersioningRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_versioning_with_options(&request, options).await {
    ///     Ok(result) => println!("versioning: {}", result.versioning_status()),
    ///     Err(error) => eprintln!("Failed to get bucket versioning: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_versioning_with_options(
        &self,
        request: &GetBucketVersioningRequest,
        options: OperationOptions,
    ) -> Result<GetBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_versioning(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_versioning(output)
    }

    /// Lists the object versions and delete markers of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::list_object_versions_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - A `ListObjectVersionsRequest` struct that contains the request
    ///   parameters.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `ListObjectVersionsResult` if the request
    /// is successful, or an error if the operation fails. When the results are
    /// truncated, feed `next_key_marker` and `next_version_id_marker` back into the
    /// following request.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectVersionsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListObjectVersionsRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     prefix: Some("dir/".to_string()),
    ///     max_keys: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_object_versions(&request).await {
    ///     Ok(result) => {
    ///         for version in result.versions() {
    ///             println!("{:?} {:?}", version.key, version.version_id);
    ///         }
    ///         for marker in result.delete_markers() {
    ///             println!("deleted {:?} {:?}", marker.key, marker.version_id);
    ///         }
    ///     }
    ///     Err(error) => eprintln!("Failed to list object versions: {}", error),
    /// }
    /// # })
    /// ```
    pub fn list_object_versions<'a>(
        &'a self,
        request: &'a ListObjectVersionsRequest,
    ) -> impl Future<
        Output = Result<ListObjectVersionsResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.list_object_versions_with_options(request, OperationOptions::default())
    }

    /// Lists the object versions and delete markers of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::list_object_versions`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - A `ListObjectVersionsRequest` struct that contains the request
    ///   parameters.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectVersionsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListObjectVersionsRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.list_object_versions_with_options(&request, options).await {
    ///     Ok(result) => println!("truncated: {}", result.is_truncated()),
    ///     Err(error) => eprintln!("Failed to list object versions: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn list_object_versions_with_options(
        &self,
        request: &ListObjectVersionsRequest,
        options: OperationOptions,
    ) -> Result<ListObjectVersionsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_object_versions(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_list_object_versions(output)
    }
}
