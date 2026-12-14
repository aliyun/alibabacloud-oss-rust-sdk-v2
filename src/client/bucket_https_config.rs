//! Client methods for bucket HTTPS configuration operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketHttpsConfigRequest, GetBucketHttpsConfigResult, PutBucketHttpsConfigRequest,
    PutBucketHttpsConfigResult,
};
use crate::transform;

impl super::Client {
    /// Restricts the TLS versions and the cipher suites that a bucket accepts on its HTTPS
    /// endpoints. Requests arriving over a version the configuration leaves out, or with a
    /// cipher suite it does not allow, are refused by the endpoint rather than served.
    ///
    /// The operation has no Delete counterpart: writing `enable: false` is how the
    /// restriction is turned back off.
    ///
    /// The body carries the whole configuration, and the service judges it: TLS management on
    /// without a version to serve, a `TLS` container without its flag, or a cipher suite set
    /// without TLS management on are all refused, and a refused write leaves the setting
    /// untouched.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_https_config_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket https config request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket https config result or an error.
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
    /// #     HttpsConfiguration, PutBucketHttpsConfigRequest, Tls,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketHttpsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     https_configuration: Some(HttpsConfiguration {
    ///         tls: Some(Tls {
    ///             enable: Some(true),
    ///             tls_versions: vec!["TLSv1.2".to_string(), "TLSv1.3".to_string()],
    ///         }),
    ///         cipher_suite: None,
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_https_config(&request).await {
    ///     Ok(put_bucket_https_config_result) => {
    ///         // Handle the put bucket https config result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_https_config<'a>(
        &'a self,
        request: &'a PutBucketHttpsConfigRequest,
    ) -> impl Future<
        Output = Result<PutBucketHttpsConfigResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_https_config_with_options(request, OperationOptions::default())
    }

    /// Restricts the TLS versions and the cipher suites that a bucket accepts, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_https_config`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket https config request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     HttpsConfiguration, PutBucketHttpsConfigRequest, Tls,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketHttpsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     https_configuration: Some(HttpsConfiguration {
    ///         tls: Some(Tls {
    ///             enable: Some(false),
    ///             tls_versions: Vec::new(),
    ///         }),
    ///         cipher_suite: None,
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_https_config_with_options(&request, options).await {
    ///     Ok(put_bucket_https_config_result) => {
    ///         // Handle the put bucket https config result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_https_config_with_options(
        &self,
        request: &PutBucketHttpsConfigRequest,
        options: OperationOptions,
    ) -> Result<PutBucketHttpsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_https_config(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_https_config(output)
    }

    /// Queries the TLS version and cipher suite configuration of a bucket.
    ///
    /// A bucket that never carried the configuration answers with `NoSuchHttpsConfig`, and the
    /// published answer carries both containers: the cipher suites a bucket never named read
    /// back as a disabled container. The written state propagates, so a read taken right after
    /// a PUT can still answer with the previous configuration.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_https_config_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket https config request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket https config result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketHttpsConfigRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketHttpsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_https_config(&request).await {
    ///     Ok(get_bucket_https_config_result) => {
    ///         let tls = get_bucket_https_config_result
    ///             .https_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.tls.as_ref());
    ///         println!("tls: {:?}", tls.map(|tls| (&tls.enable, &tls.tls_versions)));
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_https_config<'a>(
        &'a self,
        request: &'a GetBucketHttpsConfigRequest,
    ) -> impl Future<
        Output = Result<GetBucketHttpsConfigResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_https_config_with_options(request, OperationOptions::default())
    }

    /// Queries the TLS version and cipher suite configuration of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_https_config`], except that the fields set in
    /// `options` take precedence over the client configuration for this single request. Unset
    /// fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket https config request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketHttpsConfigRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketHttpsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_https_config_with_options(&request, options).await {
    ///     Ok(get_bucket_https_config_result) => {
    ///         // Handle the get bucket https config result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_https_config_with_options(
        &self,
        request: &GetBucketHttpsConfigRequest,
        options: OperationOptions,
    ) -> Result<GetBucketHttpsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_https_config(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_https_config(output)
    }
}
