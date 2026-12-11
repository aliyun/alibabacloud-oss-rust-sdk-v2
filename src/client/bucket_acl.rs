//! Client methods for bucket acl operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketAclRequest, GetBucketAclResult, PutBucketAclRequest, PutBucketAclResult,
};
use crate::transform;

impl super::Client {
    /// Retrieves the access control list (ACL) for a bucket.
    ///
    /// This method sends a GET request to the OSS server to retrieve the ACL
    /// for the specified bucket. It returns a `Result` containing the
    /// `GetBucketAclResult` if the request is successful, or an error if it
    /// fails.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_acl_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketAclRequest` object containing the bucket
    ///   name.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketAclRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_acl(&request).await {
    ///     Ok(acl) => {
    ///         // Handle the ACL response
    ///     }
    ///     Err(err) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_acl<'a>(
        &'a self,
        request: &'a GetBucketAclRequest,
    ) -> impl Future<Output = Result<GetBucketAclResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_bucket_acl_with_options(request, OperationOptions::default())
    }

    /// Retrieves the ACL for a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_acl`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketAclRequest` object containing the bucket
    ///   name.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketAclRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_acl_with_options(&request, options).await {
    ///     Ok(acl) => {
    ///         // Handle the ACL response
    ///     }
    ///     Err(err) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_acl_with_options(
        &self,
        request: &GetBucketAclRequest,
        options: OperationOptions,
    ) -> Result<GetBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_acl(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_acl(output)
    }
}

impl super::Client {
    /// Implements the `put_bucket_acl` method for the `Client` struct.
    ///
    /// This method is used to update the access control list (ACL) for a
    /// bucket. It takes a `PutBucketAclRequest` as input and returns a
    /// `Result` indicating whether the operation was successful or an error
    /// occurred.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_acl_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - A `PutBucketAclRequest` object containing the necessary
    ///   information for the operation.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketAclRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     acl: Some("public-read".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_acl(&request).await {
    ///     Ok(acl) => {
    ///         // Handle the ACL response
    ///     }
    ///     Err(err) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_acl<'a>(
        &'a self,
        request: &'a PutBucketAclRequest,
    ) -> impl Future<Output = Result<PutBucketAclResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_bucket_acl_with_options(request, OperationOptions::default())
    }

    /// Updates the ACL for a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_acl`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - A `PutBucketAclRequest` object containing the necessary
    ///   information for the operation.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketAclRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     acl: Some("public-read".to_string()),
    ///     ..Default::default()
    /// };
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_acl_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         // Handle the result
    ///     }
    ///     Err(err) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_acl_with_options(
        &self,
        request: &PutBucketAclRequest,
        options: OperationOptions,
    ) -> Result<PutBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_acl(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_acl(output)
    }
}
