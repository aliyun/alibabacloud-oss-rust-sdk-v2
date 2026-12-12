//! Client methods for object symlink operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{GetSymlinkRequest, GetSymlinkResult, PutSymlinkRequest, PutSymlinkResult};
use crate::transform;

impl super::Client {
    /// Creates a symbolic link that points to a destination object.
    ///
    /// The link can then be read like the object it points to. `symlink_target`
    /// is required, and the destination cannot itself be a symbolic link.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_symlink_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutSymlinkRequest` naming the link, its destination
    ///   and, optionally, the ACL, storage class and metadata of the link.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutSymlinkResult` if the request is
    /// successful, or an error if the operation fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutSymlinkRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutSymlinkRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-symlink".to_string()),
    ///     symlink_target: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_symlink(&request).await {
    ///     Ok(result) => println!("version id: {}", result.version_id()),
    ///     Err(error) => eprintln!("Failed to put symlink: {}", error),
    /// }
    /// # })
    /// ```
    pub fn put_symlink<'a>(
        &'a self,
        request: &'a PutSymlinkRequest,
    ) -> impl Future<Output = Result<PutSymlinkResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_symlink_with_options(request, OperationOptions::default())
    }

    /// Creates a symbolic link that points to a destination object, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_symlink`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutSymlinkRequest` naming the link and its destination.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutSymlinkRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutSymlinkRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-symlink".to_string()),
    ///     symlink_target: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_symlink_with_options(&request, options).await {
    ///     Ok(result) => println!("status: {}", result.status()),
    ///     Err(error) => eprintln!("Failed to put symlink: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn put_symlink_with_options(
        &self,
        request: &PutSymlinkRequest,
        options: OperationOptions,
    ) -> Result<PutSymlinkResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_symlink(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_symlink(output)
    }

    /// Reads the destination of a symbolic link.
    ///
    /// Reading a link requires read permission on the link itself; the
    /// destination is reported through `symlink_target()`.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_symlink_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetSymlinkRequest` naming the link and, optionally,
    ///   the version of the link.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `GetSymlinkResult` if the request is
    /// successful, or an error if the operation fails. A key that is not a
    /// symbolic link is refused by the service.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetSymlinkRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetSymlinkRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-symlink".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_symlink(&request).await {
    ///     Ok(result) => println!("symlink target: {}", result.symlink_target()),
    ///     Err(error) => eprintln!("Failed to get symlink: {}", error),
    /// }
    /// # })
    /// ```
    pub fn get_symlink<'a>(
        &'a self,
        request: &'a GetSymlinkRequest,
    ) -> impl Future<Output = Result<GetSymlinkResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_symlink_with_options(request, OperationOptions::default())
    }

    /// Reads the destination of a symbolic link, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::get_symlink`], except that the fields set in
    /// `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetSymlinkRequest` naming the link.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetSymlinkRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetSymlinkRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-symlink".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_symlink_with_options(&request, options).await {
    ///     Ok(result) => println!("symlink target: {}", result.symlink_target()),
    ///     Err(error) => eprintln!("Failed to get symlink: {}", error),
    /// }
    /// # })
    /// ```
    pub async fn get_symlink_with_options(
        &self,
        request: &GetSymlinkRequest,
        options: OperationOptions,
    ) -> Result<GetSymlinkResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_symlink(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_symlink(output)
    }
}
