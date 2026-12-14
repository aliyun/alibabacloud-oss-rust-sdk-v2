//! Client methods for public access block operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketPublicAccessBlockRequest, DeleteBucketPublicAccessBlockResult,
    DeletePublicAccessBlockRequest, DeletePublicAccessBlockResult,
    GetBucketPublicAccessBlockRequest, GetBucketPublicAccessBlockResult,
    GetPublicAccessBlockRequest, GetPublicAccessBlockResult, PutBucketPublicAccessBlockRequest,
    PutBucketPublicAccessBlockResult, PutPublicAccessBlockRequest, PutPublicAccessBlockResult,
};
use crate::transform;

impl super::Client {
    /// Turns Block Public Access on or off for the whole account, which is every bucket under it.
    /// With it on, the resources that grant access to everyone — a public-read ACL, a policy that
    /// names `AllUsers` — are ignored rather than served.
    ///
    /// The operation addresses the account through the endpoint host, so its request carries no
    /// bucket. A bucket can still carry its own setting, which
    /// [`Self::put_bucket_public_access_block`] writes.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put public access block result or an error.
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
    /// #     PublicAccessBlockConfiguration, PutPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutPublicAccessBlockRequest {
    ///     public_access_block_configuration: Some(PublicAccessBlockConfiguration {
    ///         block_public_access: Some(true),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_public_access_block(&request).await {
    ///     Ok(put_public_access_block_result) => {
    ///         // Handle the put public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_public_access_block<'a>(
        &'a self,
        request: &'a PutPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<PutPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_public_access_block_with_options(request, OperationOptions::default())
    }

    /// Turns Block Public Access on or off for the account, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_public_access_block`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write timeout
    ///   of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PublicAccessBlockConfiguration, PutPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutPublicAccessBlockRequest {
    ///     public_access_block_configuration: Some(PublicAccessBlockConfiguration {
    ///         block_public_access: Some(false),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(put_public_access_block_result) => {
    ///         // Handle the put public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_public_access_block_with_options(
        &self,
        request: &PutPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<PutPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_public_access_block(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_public_access_block(output)
    }

    /// Queries the account-wide Block Public Access setting. The request carries no bucket: the
    /// setting belongs to the account the credentials act for.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get public access block result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetPublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetPublicAccessBlockRequest {
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_public_access_block(&request).await {
    ///     Ok(get_public_access_block_result) => {
    ///         let blocked = get_public_access_block_result
    ///             .public_access_block_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.block_public_access);
    ///         println!("block public access: {:?}", blocked);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_public_access_block<'a>(
        &'a self,
        request: &'a GetPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<GetPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_public_access_block_with_options(request, OperationOptions::default())
    }

    /// Queries the account-wide Block Public Access setting, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_public_access_block`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write timeout
    ///   of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetPublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetPublicAccessBlockRequest {
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_public_access_block_with_options(&request, options).await {
    ///     Ok(get_public_access_block_result) => {
    ///         // Handle the get public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_public_access_block_with_options(
        &self,
        request: &GetPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<GetPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_public_access_block(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_public_access_block(output)
    }

    /// Resets the account-wide Block Public Access setting, which is how the account goes back to
    /// serving the resources that grant access to everyone. Answered with `204 No Content`, and the
    /// setting it clears is the flag [`Self::put_public_access_block`] writes.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete public access block result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeletePublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeletePublicAccessBlockRequest {
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_public_access_block(&request).await {
    ///     Ok(delete_public_access_block_result) => {
    ///         // Handle the delete public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_public_access_block<'a>(
        &'a self,
        request: &'a DeletePublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<DeletePublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_public_access_block_with_options(request, OperationOptions::default())
    }

    /// Resets the account-wide Block Public Access setting, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_public_access_block`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write timeout
    ///   of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeletePublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeletePublicAccessBlockRequest {
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .delete_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(delete_public_access_block_result) => {
    ///         // Handle the delete public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_public_access_block_with_options(
        &self,
        request: &DeletePublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<DeletePublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_public_access_block(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_public_access_block(output)
    }

    /// Turns Block Public Access on or off for one bucket, next to the
    /// [account-wide](Self::put_public_access_block) setting the same credentials carry.
    ///
    /// The body carries the whole container, and the operation writes the flag it is given:
    /// `false` is a write rather than an absence, so the setting has to reach the service.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket public access block result or an error.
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
    /// #     PublicAccessBlockConfiguration, PutBucketPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     public_access_block_configuration: Some(PublicAccessBlockConfiguration {
    ///         block_public_access: Some(true),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_public_access_block(&request).await {
    ///     Ok(put_bucket_public_access_block_result) => {
    ///         // Handle the put bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_public_access_block<'a>(
        &'a self,
        request: &'a PutBucketPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<PutBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_public_access_block_with_options(request, OperationOptions::default())
    }

    /// Turns Block Public Access on or off for one bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_public_access_block`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write timeout
    ///   of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PublicAccessBlockConfiguration, PutBucketPublicAccessBlockRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     public_access_block_configuration: Some(PublicAccessBlockConfiguration {
    ///         block_public_access: Some(false),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_bucket_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(put_bucket_public_access_block_result) => {
    ///         // Handle the put bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_public_access_block_with_options(
        &self,
        request: &PutBucketPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<PutBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_public_access_block(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_public_access_block(output)
    }

    /// Queries the Block Public Access setting of a bucket.
    ///
    /// The read answers whether or not anybody configured the bucket, so a bucket that carries no
    /// setting of its own reports the flag it follows rather than refusing the request.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket public access block result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketPublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_public_access_block(&request).await {
    ///     Ok(get_bucket_public_access_block_result) => {
    ///         let blocked = get_bucket_public_access_block_result
    ///             .public_access_block_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.block_public_access);
    ///         println!("block public access: {:?}", blocked);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_public_access_block<'a>(
        &'a self,
        request: &'a GetBucketPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<GetBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_public_access_block_with_options(request, OperationOptions::default())
    }

    /// Queries the Block Public Access setting of a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_public_access_block`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write timeout
    ///   of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketPublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .get_bucket_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(get_bucket_public_access_block_result) => {
    ///         // Handle the get bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_public_access_block_with_options(
        &self,
        request: &GetBucketPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<GetBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_public_access_block(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_public_access_block(output)
    }

    /// Deletes the Block Public Access setting of a bucket, leaving the bucket without a container
    /// of its own. Answered with `204 No Content`, and unlike the `false` a PUT writes, the Delete
    /// takes the setting away — after which the read reports `false`.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_public_access_block_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket public access block request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete bucket public access block result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketPublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket_public_access_block(&request).await {
    ///     Ok(delete_bucket_public_access_block_result) => {
    ///         // Handle the delete bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket_public_access_block<'a>(
        &'a self,
        request: &'a DeleteBucketPublicAccessBlockRequest,
    ) -> impl Future<
        Output = Result<
            DeleteBucketPublicAccessBlockResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.delete_bucket_public_access_block_with_options(request, OperationOptions::default())
    }

    /// Deletes the Block Public Access setting of a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_bucket_public_access_block`], except that the fields set
    /// in `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket public access block request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write timeout
    ///   of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketPublicAccessBlockRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketPublicAccessBlockRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .delete_bucket_public_access_block_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(delete_bucket_public_access_block_result) => {
    ///         // Handle the delete bucket public access block result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_public_access_block_with_options(
        &self,
        request: &DeleteBucketPublicAccessBlockRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket_public_access_block(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket_public_access_block(output)
    }
}
