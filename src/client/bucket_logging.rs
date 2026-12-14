//! Client methods for bucket logging operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketLoggingRequest, DeleteBucketLoggingResult, DeleteUserDefinedLogFieldsConfigRequest,
    DeleteUserDefinedLogFieldsConfigResult, GetBucketLoggingRequest, GetBucketLoggingResult,
    GetUserDefinedLogFieldsConfigRequest, GetUserDefinedLogFieldsConfigResult,
    PutBucketLoggingRequest, PutBucketLoggingResult, PutUserDefinedLogFieldsConfigRequest,
    PutUserDefinedLogFieldsConfigResult,
};
use crate::transform;

impl super::Client {
    /// Enables access log collection for a bucket. Once enabled, OSS generates
    /// logs every hour and stores them as objects in the destination bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_logging_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket logging request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket logging result or an error.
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
    /// #     BucketLoggingStatus, LoggingEnabled, PutBucketLoggingRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketLoggingRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     bucket_logging_status: Some(BucketLoggingStatus {
    ///         logging_enabled: Some(LoggingEnabled {
    ///             target_bucket: Some("example-logs".to_string()),
    ///             target_prefix: Some("log-".to_string()),
    ///             ..Default::default()
    ///         }),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_logging(&request).await {
    ///     Ok(put_bucket_logging_result) => {
    ///         // Handle the put bucket logging result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_logging<'a>(
        &'a self,
        request: &'a PutBucketLoggingRequest,
    ) -> impl Future<
        Output = Result<PutBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_logging_with_options(request, OperationOptions::default())
    }

    /// Enables access log collection for a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::put_bucket_logging`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket logging request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     BucketLoggingStatus, PutBucketLoggingRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketLoggingRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     bucket_logging_status: Some(BucketLoggingStatus::default()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_logging_with_options(&request, options).await {
    ///     Ok(put_bucket_logging_result) => {
    ///         // Handle the put bucket logging result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_logging_with_options(
        &self,
        request: &PutBucketLoggingRequest,
        options: OperationOptions,
    ) -> Result<PutBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_logging(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_logging(output)
    }

    /// Queries the configurations of access log collection of a bucket. Only the
    /// owner of a bucket can query them.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_logging_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket logging request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket logging result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketLoggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketLoggingRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_logging(&request).await {
    ///     Ok(get_bucket_logging_result) => {
    ///         let enabled = get_bucket_logging_result
    ///             .bucket_logging_status
    ///             .as_ref()
    ///             .and_then(|status| status.logging_enabled.as_ref())
    ///             .filter(|state| state.target_bucket.is_some());
    ///         if let Some(enabled) = enabled {
    ///             println!("{:?} {:?}", enabled.target_bucket, enabled.target_prefix);
    ///         }
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_logging<'a>(
        &'a self,
        request: &'a GetBucketLoggingRequest,
    ) -> impl Future<
        Output = Result<GetBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_logging_with_options(request, OperationOptions::default())
    }

    /// Queries the configurations of access log collection of a bucket,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_logging`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket logging request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketLoggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketLoggingRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_logging_with_options(&request, options).await {
    ///     Ok(get_bucket_logging_result) => {
    ///         // Handle the get bucket logging result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_logging_with_options(
        &self,
        request: &GetBucketLoggingRequest,
        options: OperationOptions,
    ) -> Result<GetBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_logging(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_logging(output)
    }

    /// Disables the logging feature for a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_logging_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket logging request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete bucket logging result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketLoggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketLoggingRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket_logging(&request).await {
    ///     Ok(delete_bucket_logging_result) => {
    ///         // Handle the delete bucket logging result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket_logging<'a>(
        &'a self,
        request: &'a DeleteBucketLoggingRequest,
    ) -> impl Future<
        Output = Result<DeleteBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_bucket_logging_with_options(request, OperationOptions::default())
    }

    /// Disables the logging feature for a bucket, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::delete_bucket_logging`], except that the
    /// fields set in `options` take precedence over the client configuration for
    /// this single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket logging request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketLoggingRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketLoggingRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_bucket_logging_with_options(&request, options).await {
    ///     Ok(delete_bucket_logging_result) => {
    ///         // Handle the delete bucket logging result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_logging_with_options(
        &self,
        request: &DeleteBucketLoggingRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket_logging(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket_logging(output)
    }

    /// Configures the custom fields of the real-time logs of a bucket. The
    /// specified request headers and URL parameters are appended to every log
    /// entry the service writes for this bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call
    /// [`Self::put_user_defined_log_fields_config_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put user defined log fields config request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put user defined log fields config
    /// result or an error.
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
    /// #     LoggingHeaderSet, PutUserDefinedLogFieldsConfigRequest,
    /// #     UserDefinedLogFieldsConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutUserDefinedLogFieldsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     user_defined_log_fields_configuration: Some(UserDefinedLogFieldsConfiguration {
    ///         header_set: Some(LoggingHeaderSet {
    ///             headers: vec!["x-my-header".to_string()],
    ///         }),
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_user_defined_log_fields_config(&request).await {
    ///     Ok(put_user_defined_log_fields_config_result) => {
    ///         // Handle the put user defined log fields config result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_user_defined_log_fields_config<'a>(
        &'a self,
        request: &'a PutUserDefinedLogFieldsConfigRequest,
    ) -> impl Future<
        Output = Result<
            PutUserDefinedLogFieldsConfigResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.put_user_defined_log_fields_config_with_options(request, OperationOptions::default())
    }

    /// Configures the custom fields of the real-time logs of a bucket, overriding
    /// the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_user_defined_log_fields_config`], except
    /// that the fields set in `options` take precedence over the client
    /// configuration for this single request. Unset fields fall back to the client
    /// configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put user defined log fields config request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    pub async fn put_user_defined_log_fields_config_with_options(
        &self,
        request: &PutUserDefinedLogFieldsConfigRequest,
        options: OperationOptions,
    ) -> Result<PutUserDefinedLogFieldsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_user_defined_log_fields_config(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_user_defined_log_fields_config(output)
    }

    /// Queries the custom fields of the real-time logs of a bucket. Only the owner
    /// of a bucket can query them.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call
    /// [`Self::get_user_defined_log_fields_config_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get user defined log fields config request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get user defined log fields config
    /// result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetUserDefinedLogFieldsConfigRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetUserDefinedLogFieldsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_user_defined_log_fields_config(&request).await {
    ///     Ok(get_user_defined_log_fields_config_result) => {
    ///         let configured = get_user_defined_log_fields_config_result
    ///             .user_defined_log_fields_configuration
    ///             .filter(|state| state.header_set.is_some() || state.param_set.is_some());
    ///         println!("{:?}", configured);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_user_defined_log_fields_config<'a>(
        &'a self,
        request: &'a GetUserDefinedLogFieldsConfigRequest,
    ) -> impl Future<
        Output = Result<
            GetUserDefinedLogFieldsConfigResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.get_user_defined_log_fields_config_with_options(request, OperationOptions::default())
    }

    /// Queries the custom fields of the real-time logs of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_user_defined_log_fields_config`], except
    /// that the fields set in `options` take precedence over the client
    /// configuration for this single request. Unset fields fall back to the client
    /// configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get user defined log fields config request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    pub async fn get_user_defined_log_fields_config_with_options(
        &self,
        request: &GetUserDefinedLogFieldsConfigRequest,
        options: OperationOptions,
    ) -> Result<GetUserDefinedLogFieldsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_user_defined_log_fields_config(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_user_defined_log_fields_config(output)
    }

    /// Deletes the custom fields of the real-time logs of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call
    /// [`Self::delete_user_defined_log_fields_config_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete user defined log fields config request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete user defined log fields config
    /// result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteUserDefinedLogFieldsConfigRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteUserDefinedLogFieldsConfigRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_user_defined_log_fields_config(&request).await {
    ///     Ok(delete_user_defined_log_fields_config_result) => {
    ///         // Handle the delete user defined log fields config result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_user_defined_log_fields_config<'a>(
        &'a self,
        request: &'a DeleteUserDefinedLogFieldsConfigRequest,
    ) -> impl Future<
        Output = Result<
            DeleteUserDefinedLogFieldsConfigResult,
            Box<dyn std::error::Error + Send + Sync>,
        >,
    > + Send
    + 'a {
        self.delete_user_defined_log_fields_config_with_options(
            request,
            OperationOptions::default(),
        )
    }

    /// Deletes the custom fields of the real-time logs of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_user_defined_log_fields_config`], except
    /// that the fields set in `options` take precedence over the client
    /// configuration for this single request. Unset fields fall back to the client
    /// configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete user defined log fields config request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    pub async fn delete_user_defined_log_fields_config_with_options(
        &self,
        request: &DeleteUserDefinedLogFieldsConfigRequest,
        options: OperationOptions,
    ) -> Result<DeleteUserDefinedLogFieldsConfigResult, Box<dyn std::error::Error + Send + Sync>>
    {
        let input = transform::from_delete_user_defined_log_fields_config(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_user_defined_log_fields_config(output)
    }
}
