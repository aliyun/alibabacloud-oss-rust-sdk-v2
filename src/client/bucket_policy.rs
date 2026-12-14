//! Client methods for bucket policy operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketPolicyRequest, DeleteBucketPolicyResult, GetBucketPolicyRequest,
    GetBucketPolicyResult, GetBucketPolicyStatusRequest, GetBucketPolicyStatusResult,
    PutBucketPolicyRequest, PutBucketPolicyResult,
};
use crate::transform;

impl super::Client {
    /// Attaches a resource policy to a bucket, which grants or denies access to the
    /// bucket and its objects for the accounts the policy names.
    ///
    /// The whole policy is replaced on every write, so a document that omits a
    /// statement the bucket already carried drops it.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_policy_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket policy request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket policy result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketPolicyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketPolicyRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     body: Some(
    ///         r#"{"Version":"1","Statement":[{"Effect":"Deny","Principal":["*"],
    ///             "Action":["oss:GetObject"],"Resource":["acs:oss:*:*:example-bucket/*"]}]}"#
    ///             .to_string(),
    ///     ),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_policy(&request).await {
    ///     Ok(put_bucket_policy_result) => {
    ///         // Handle the put bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_policy<'a>(
        &'a self,
        request: &'a PutBucketPolicyRequest,
    ) -> impl Future<
        Output = Result<PutBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_policy_with_options(request, OperationOptions::default())
    }

    /// Attaches a resource policy to a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_policy`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket policy request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketPolicyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketPolicyRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     body: Some(r#"{"Version":"1","Statement":[]}"#.to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_policy_with_options(&request, options).await {
    ///     Ok(put_bucket_policy_result) => {
    ///         // Handle the put bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_policy_with_options(
        &self,
        request: &PutBucketPolicyRequest,
        options: OperationOptions,
    ) -> Result<PutBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_policy(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_policy(output)
    }

    /// Reads the resource policy of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_policy_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket policy request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket policy result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketPolicyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketPolicyRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_policy(&request).await {
    ///     Ok(get_bucket_policy_result) => {
    ///         // The document comes back verbatim, so parsing it is left to the caller.
    ///         println!("policy {:?}", get_bucket_policy_result.body.as_deref());
    ///     }
    ///     Err(error) => {
    ///         // A bucket that carries no policy answers 404 with the
    ///         // NoSuchBucketPolicy code, which is also what a delete leaves behind.
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_policy<'a>(
        &'a self,
        request: &'a GetBucketPolicyRequest,
    ) -> impl Future<
        Output = Result<GetBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_policy_with_options(request, OperationOptions::default())
    }

    /// Reads the resource policy of a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_policy`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket policy request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketPolicyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketPolicyRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_policy_with_options(&request, options).await {
    ///     Ok(get_bucket_policy_result) => {
    ///         // Handle the get bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_policy_with_options(
        &self,
        request: &GetBucketPolicyRequest,
        options: OperationOptions,
    ) -> Result<GetBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_policy(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_policy(output)
    }

    /// Deletes the resource policy of a bucket, which revokes every grant the policy
    /// carried.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_policy_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket policy request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete bucket policy result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketPolicyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketPolicyRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket_policy(&request).await {
    ///     Ok(delete_bucket_policy_result) => {
    ///         // Handle the delete bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket_policy<'a>(
        &'a self,
        request: &'a DeleteBucketPolicyRequest,
    ) -> impl Future<
        Output = Result<DeleteBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_bucket_policy_with_options(request, OperationOptions::default())
    }

    /// Deletes the resource policy of a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_bucket_policy`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket policy request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketPolicyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketPolicyRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_bucket_policy_with_options(&request, options).await {
    ///     Ok(delete_bucket_policy_result) => {
    ///         // Handle the delete bucket policy result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_policy_with_options(
        &self,
        request: &DeleteBucketPolicyRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket_policy(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket_policy(output)
    }

    /// Reports whether the resource policy of a bucket grants public access.
    ///
    /// The verdict is derived from the policy the bucket carries rather than stored
    /// beside it, so a bucket that carries no policy reads back as not public.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_policy_status_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket policy status request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket policy status result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketPolicyStatusRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketPolicyStatusRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_policy_status(&request).await {
    ///     Ok(get_bucket_policy_status_result) => {
    ///         let is_public = get_bucket_policy_status_result
    ///             .policy_status
    ///             .as_ref()
    ///             .and_then(|status| status.is_public);
    ///         println!("public access: {:?}", is_public);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_policy_status<'a>(
        &'a self,
        request: &'a GetBucketPolicyStatusRequest,
    ) -> impl Future<
        Output = Result<GetBucketPolicyStatusResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_policy_status_with_options(request, OperationOptions::default())
    }

    /// Reports whether the resource policy of a bucket grants public access,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_policy_status`], except that the fields
    /// set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket policy status request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketPolicyStatusRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketPolicyStatusRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_policy_status_with_options(&request, options).await {
    ///     Ok(get_bucket_policy_status_result) => {
    ///         // Handle the get bucket policy status result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_policy_status_with_options(
        &self,
        request: &GetBucketPolicyStatusRequest,
        options: OperationOptions,
    ) -> Result<GetBucketPolicyStatusResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_policy_status(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_policy_status(output)
    }
}
