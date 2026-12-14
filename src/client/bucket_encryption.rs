//! Client methods for bucket encryption operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketEncryptionRequest, DeleteBucketEncryptionResult, GetBucketEncryptionRequest,
    GetBucketEncryptionResult, PutBucketEncryptionRequest, PutBucketEncryptionResult,
};
use crate::transform;

impl super::Client {
    /// Configures the default server-side encryption method of a bucket. Objects
    /// uploaded afterwards are encrypted with that method unless the request states
    /// otherwise.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_encryption_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket encryption request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket encryption result or an error.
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
    /// #     ApplyServerSideEncryptionByDefault, PutBucketEncryptionRequest,
    /// #     ServerSideEncryptionRule,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketEncryptionRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     server_side_encryption_rule: Some(ServerSideEncryptionRule {
    ///         apply_server_side_encryption_by_default: Some(
    ///             ApplyServerSideEncryptionByDefault {
    ///                 sse_algorithm: Some("AES256".to_string()),
    ///                 ..Default::default()
    ///             },
    ///         ),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_encryption(&request).await {
    ///     Ok(put_bucket_encryption_result) => {
    ///         // Handle the put bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_encryption<'a>(
        &'a self,
        request: &'a PutBucketEncryptionRequest,
    ) -> impl Future<
        Output = Result<PutBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_encryption_with_options(request, OperationOptions::default())
    }

    /// Configures the default server-side encryption method of a bucket, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_encryption`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket encryption request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     ApplyServerSideEncryptionByDefault, PutBucketEncryptionRequest,
    /// #     ServerSideEncryptionRule,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketEncryptionRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     server_side_encryption_rule: Some(ServerSideEncryptionRule {
    ///         apply_server_side_encryption_by_default: Some(
    ///             ApplyServerSideEncryptionByDefault {
    ///                 sse_algorithm: Some("KMS".to_string()),
    ///                 kms_data_encryption: Some("SM4".to_string()),
    ///                 ..Default::default()
    ///             },
    ///         ),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_encryption_with_options(&request, options).await {
    ///     Ok(put_bucket_encryption_result) => {
    ///         // Handle the put bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_encryption_with_options(
        &self,
        request: &PutBucketEncryptionRequest,
        options: OperationOptions,
    ) -> Result<PutBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_encryption(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_encryption(output)
    }

    /// Queries the default server-side encryption method of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_encryption_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket encryption request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket encryption result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketEncryptionRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketEncryptionRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_encryption(&request).await {
    ///     Ok(get_bucket_encryption_result) => {
    ///         let algorithm = get_bucket_encryption_result
    ///             .server_side_encryption_rule
    ///             .as_ref()
    ///             .and_then(|rule| rule.apply_server_side_encryption_by_default.as_ref())
    ///             .and_then(|by_default| by_default.sse_algorithm.as_deref());
    ///         println!("encrypted with {:?}", algorithm);
    ///     }
    ///     Err(error) => {
    ///         // A bucket that never configured a rule answers 404 with the
    ///         // NoSuchServerSideEncryptionRule code, which is also what a delete
    ///         // leaves behind.
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_encryption<'a>(
        &'a self,
        request: &'a GetBucketEncryptionRequest,
    ) -> impl Future<
        Output = Result<GetBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_encryption_with_options(request, OperationOptions::default())
    }

    /// Queries the default server-side encryption method of a bucket, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_encryption`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket encryption request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketEncryptionRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketEncryptionRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_encryption_with_options(&request, options).await {
    ///     Ok(get_bucket_encryption_result) => {
    ///         // Handle the get bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_encryption_with_options(
        &self,
        request: &GetBucketEncryptionRequest,
        options: OperationOptions,
    ) -> Result<GetBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_encryption(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_encryption(output)
    }

    /// Deletes the default server-side encryption method of a bucket, which leaves
    /// the objects that are already stored encrypted.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_encryption_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket encryption request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete bucket encryption result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketEncryptionRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketEncryptionRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket_encryption(&request).await {
    ///     Ok(delete_bucket_encryption_result) => {
    ///         // Handle the delete bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket_encryption<'a>(
        &'a self,
        request: &'a DeleteBucketEncryptionRequest,
    ) -> impl Future<
        Output = Result<DeleteBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_bucket_encryption_with_options(request, OperationOptions::default())
    }

    /// Deletes the default server-side encryption method of a bucket, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_bucket_encryption`], except that the
    /// fields set in `options` take precedence over the client configuration for
    /// this single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket encryption request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketEncryptionRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketEncryptionRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_bucket_encryption_with_options(&request, options).await {
    ///     Ok(delete_bucket_encryption_result) => {
    ///         // Handle the delete bucket encryption result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_encryption_with_options(
        &self,
        request: &DeleteBucketEncryptionRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket_encryption(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket_encryption(output)
    }
}
