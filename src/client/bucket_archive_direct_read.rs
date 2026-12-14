//! Client methods for bucket archive direct read operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketArchiveDirectReadRequest, GetBucketArchiveDirectReadResult,
    PutBucketArchiveDirectReadRequest, PutBucketArchiveDirectReadResult,
};
use crate::transform;

impl super::Client {
    /// Turns real-time access of Archive objects on or off for a bucket. With the setting on,
    /// an Archive object of the bucket is read directly instead of being restored first, and
    /// the read is billed as a real-time access retrieval rather than as a restore.
    ///
    /// The operation has no Delete counterpart: writing `enabled: false` is how the setting is
    /// turned back off.
    ///
    /// The body carries the whole container, and the service judges it: a container that leaves
    /// the `Enabled` element out is serialized faithfully and refused with `MalformedXML`, while
    /// a refused write leaves the setting where it was.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_archive_direct_read_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket archive direct read request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket archive direct read result or an error.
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
    /// #     ArchiveDirectReadConfiguration, PutBucketArchiveDirectReadRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketArchiveDirectReadRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     archive_direct_read_configuration: Some(ArchiveDirectReadConfiguration {
    ///         enabled: Some(true),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_archive_direct_read(&request).await {
    ///     Ok(put_bucket_archive_direct_read_result) => {
    ///         // Handle the put bucket archive direct read result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_archive_direct_read<'a>(
        &'a self,
        request: &'a PutBucketArchiveDirectReadRequest,
    ) -> impl Future<
        Output = Result<PutBucketArchiveDirectReadResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_archive_direct_read_with_options(request, OperationOptions::default())
    }

    /// Turns real-time access of Archive objects on or off for a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_archive_direct_read`], except that the fields
    /// set in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket archive direct read request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write
    ///   timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     ArchiveDirectReadConfiguration, PutBucketArchiveDirectReadRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketArchiveDirectReadRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     archive_direct_read_configuration: Some(ArchiveDirectReadConfiguration {
    ///         enabled: Some(false),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .put_bucket_archive_direct_read_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(put_bucket_archive_direct_read_result) => {
    ///         // Handle the put bucket archive direct read result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_archive_direct_read_with_options(
        &self,
        request: &PutBucketArchiveDirectReadRequest,
        options: OperationOptions,
    ) -> Result<PutBucketArchiveDirectReadResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_archive_direct_read(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_archive_direct_read(output)
    }

    /// Queries whether the Archive objects of a bucket are read in real time rather than
    /// after a restore.
    ///
    /// Every bucket has the setting: a bucket nobody configured answers `false` rather than
    /// refusing the read the way an unset logging or transfer acceleration configuration does.
    /// The written state propagates, so a read taken right after a PUT can still answer with the
    /// previous value.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_archive_direct_read_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket archive direct read request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket archive direct read result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketArchiveDirectReadRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketArchiveDirectReadRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_archive_direct_read(&request).await {
    ///     Ok(get_bucket_archive_direct_read_result) => {
    ///         // Handle the get bucket archive direct read result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_archive_direct_read<'a>(
        &'a self,
        request: &'a GetBucketArchiveDirectReadRequest,
    ) -> impl Future<
        Output = Result<GetBucketArchiveDirectReadResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_archive_direct_read_with_options(request, OperationOptions::default())
    }

    /// Queries whether the Archive objects of a bucket are read in real time rather than
    /// after a restore, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_archive_direct_read`], except that the fields
    /// set in `options` take precedence over the client configuration for this single request.
    /// Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket archive direct read request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the read/write
    ///   timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketArchiveDirectReadRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketArchiveDirectReadRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client
    ///     .get_bucket_archive_direct_read_with_options(&request, options)
    ///     .await
    /// {
    ///     Ok(get_bucket_archive_direct_read_result) => {
    ///         // Handle the get bucket archive direct read result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_archive_direct_read_with_options(
        &self,
        request: &GetBucketArchiveDirectReadRequest,
        options: OperationOptions,
    ) -> Result<GetBucketArchiveDirectReadResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_archive_direct_read(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_archive_direct_read(output)
    }
}
