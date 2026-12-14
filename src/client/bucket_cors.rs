//! Client methods for bucket CORS operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    DeleteBucketCorsRequest, DeleteBucketCorsResult, GetBucketCorsRequest, GetBucketCorsResult,
    OptionObjectRequest, OptionObjectResult, PutBucketCorsRequest, PutBucketCorsResult,
};
use crate::transform;

impl super::Client {
    /// Configures cross-origin resource sharing (CORS) rules for a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_cors_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket cors request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket cors result or an error.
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
    /// #     CORSConfiguration, CORSRule, PutBucketCorsRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketCorsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     cors_configuration: Some(CORSConfiguration {
    ///         cors_rules: vec![CORSRule {
    ///             allowed_origins: vec!["*".to_string()],
    ///             allowed_methods: vec!["PUT".to_string(), "GET".to_string()],
    ///             ..Default::default()
    ///         }],
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_cors(&request).await {
    ///     Ok(put_bucket_cors_result) => {
    ///         // Handle the put bucket cors result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_cors<'a>(
        &'a self,
        request: &'a PutBucketCorsRequest,
    ) -> impl Future<Output = Result<PutBucketCorsResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_bucket_cors_with_options(request, OperationOptions::default())
    }

    /// Configures cross-origin resource sharing (CORS) rules for a bucket,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_cors`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket cors request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     CORSConfiguration, PutBucketCorsRequest,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketCorsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     cors_configuration: Some(CORSConfiguration::default()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_cors_with_options(&request, options).await {
    ///     Ok(put_bucket_cors_result) => {
    ///         // Handle the put bucket cors result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_cors_with_options(
        &self,
        request: &PutBucketCorsRequest,
        options: OperationOptions,
    ) -> Result<PutBucketCorsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_cors(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_cors(output)
    }

    /// Queries the cross-origin resource sharing (CORS) rules that are configured
    /// for a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_cors_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket cors request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket cors result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketCorsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketCorsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_cors(&request).await {
    ///     Ok(get_bucket_cors_result) => {
    ///         if let Some(config) = get_bucket_cors_result.cors_configuration.as_ref() {
    ///             for rule in &config.cors_rules {
    ///                 println!("{:?} {:?}", rule.allowed_origins, rule.allowed_methods);
    ///             }
    ///         }
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_cors<'a>(
        &'a self,
        request: &'a GetBucketCorsRequest,
    ) -> impl Future<Output = Result<GetBucketCorsResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_bucket_cors_with_options(request, OperationOptions::default())
    }

    /// Queries the cross-origin resource sharing (CORS) rules configured for a
    /// bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_cors`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket cors request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketCorsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketCorsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_cors_with_options(&request, options).await {
    ///     Ok(get_bucket_cors_result) => {
    ///         // Handle the get bucket cors result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_cors_with_options(
        &self,
        request: &GetBucketCorsRequest,
        options: OperationOptions,
    ) -> Result<GetBucketCorsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_cors(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_cors(output)
    }

    /// Disables the cross-origin resource sharing (CORS) feature and deletes all
    /// CORS rules for a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::delete_bucket_cors_with_options`] to override
    /// them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket cors request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the delete bucket cors result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketCorsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketCorsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket_cors(&request).await {
    ///     Ok(delete_bucket_cors_result) => {
    ///         // Handle the delete bucket cors result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn delete_bucket_cors<'a>(
        &'a self,
        request: &'a DeleteBucketCorsRequest,
    ) -> impl Future<
        Output = Result<DeleteBucketCorsResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.delete_bucket_cors_with_options(request, OperationOptions::default())
    }

    /// Disables the cross-origin resource sharing (CORS) feature and deletes all
    /// CORS rules for a bucket, overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::delete_bucket_cors`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The delete bucket cors request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketCorsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketCorsRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.delete_bucket_cors_with_options(&request, options).await {
    ///     Ok(delete_bucket_cors_result) => {
    ///         // Handle the delete bucket cors result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket_cors_with_options(
        &self,
        request: &DeleteBucketCorsRequest,
        options: OperationOptions,
    ) -> Result<DeleteBucketCorsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket_cors(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_delete_bucket_cors(output)
    }

    /// Asks the bucket's CORS rules whether a cross-origin request for an object is allowed, which
    /// is what a browser's preflight does before it sends the real request.
    ///
    /// The operation is the family's only OPTIONS request. It carries no body and no subresource, so
    /// the answer arrives as response headers, and a preflight the rules do not match is reported by
    /// the headers being absent rather than by an error. What the answer says is decided by the CORS
    /// rules of the bucket, not by the object the request names.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::option_object_with_options`] to override them
    /// for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The option object request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the option object result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::OptionObjectRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = OptionObjectRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     key: Some("example-object".to_string()),
    ///     origin: Some("http://example.com".to_string()),
    ///     access_control_request_method: Some("PUT".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.option_object(&request).await {
    ///     Ok(option_object_result) => {
    ///         // Handle the option object result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn option_object<'a>(
        &'a self,
        request: &'a OptionObjectRequest,
    ) -> impl Future<Output = Result<OptionObjectResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.option_object_with_options(request, OperationOptions::default())
    }

    /// Asks the bucket's CORS rules about a cross-origin request, overriding the per-operation
    /// options.
    ///
    /// Behaves exactly like [`Self::option_object`], except that the fields set
    /// in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The option object request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::OptionObjectRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = OptionObjectRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     key: Some("example-object".to_string()),
    ///     origin: Some("http://example.com".to_string()),
    ///     access_control_request_method: Some("PUT".to_string()),
    ///     access_control_request_headers: Some("x-oss-test1,x-oss-test2".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.option_object_with_options(&request, options).await {
    ///     Ok(option_object_result) => {
    ///         // Handle the option object result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn option_object_with_options(
        &self,
        request: &OptionObjectRequest,
        options: OperationOptions,
    ) -> Result<OptionObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_option_object(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_option_object(output)
    }
}
