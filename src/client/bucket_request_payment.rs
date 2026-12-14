//! Client methods for bucket request payment operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetBucketRequestPaymentRequest, GetBucketRequestPaymentResult, PutBucketRequestPaymentRequest,
    PutBucketRequestPaymentResult,
};
use crate::transform;

impl super::Client {
    /// Configures who pays the request and traffic fees of a bucket. With `Requester`,
    /// callers that are not the bucket owner pay for their own access and have to name
    /// themselves in the `x-oss-request-payer` header of every request.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_bucket_request_payment_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket request payment request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the put bucket request payment result or an error.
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
    /// #     PutBucketRequestPaymentRequest, RequestPaymentConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRequestPaymentRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     request_payment_configuration: Some(RequestPaymentConfiguration {
    ///         payer: Some("Requester".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket_request_payment(&request).await {
    ///     Ok(put_bucket_request_payment_result) => {
    ///         // Handle the put bucket request payment result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn put_bucket_request_payment<'a>(
        &'a self,
        request: &'a PutBucketRequestPaymentRequest,
    ) -> impl Future<
        Output = Result<PutBucketRequestPaymentResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.put_bucket_request_payment_with_options(request, OperationOptions::default())
    }

    /// Configures who pays the request and traffic fees of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::put_bucket_request_payment`], except that the fields
    /// set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The put bucket request payment request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{
    /// #     PutBucketRequestPaymentRequest, RequestPaymentConfiguration,
    /// # };
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRequestPaymentRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     request_payment_configuration: Some(RequestPaymentConfiguration {
    ///         payer: Some("BucketOwner".to_string()),
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_bucket_request_payment_with_options(&request, options).await {
    ///     Ok(put_bucket_request_payment_result) => {
    ///         // Handle the put bucket request payment result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket_request_payment_with_options(
        &self,
        request: &PutBucketRequestPaymentRequest,
        options: OperationOptions,
    ) -> Result<PutBucketRequestPaymentResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_request_payment(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_bucket_request_payment(output)
    }

    /// Queries who pays the request and traffic fees of a bucket.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_bucket_request_payment_with_options`] to
    /// override them for a single request.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket request payment request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the get bucket request payment result or an error.
    ///
    /// # Errors
    ///
    /// This function can return any error that implements the
    /// `std::error::Error` trait.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketRequestPaymentRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketRequestPaymentRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_request_payment(&request).await {
    ///     Ok(get_bucket_request_payment_result) => {
    ///         // A bucket that never configured the setting answers with its default,
    ///         // so the read does not fail the way an unset encryption rule does.
    ///         let payer = get_bucket_request_payment_result
    ///             .request_payment_configuration
    ///             .as_ref()
    ///             .and_then(|configuration| configuration.payer.as_deref());
    ///         println!("paid by {:?}", payer);
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub fn get_bucket_request_payment<'a>(
        &'a self,
        request: &'a GetBucketRequestPaymentRequest,
    ) -> impl Future<
        Output = Result<GetBucketRequestPaymentResult, Box<dyn std::error::Error + Send + Sync>>,
    > + Send
    + 'a {
        self.get_bucket_request_payment_with_options(request, OperationOptions::default())
    }

    /// Queries who pays the request and traffic fees of a bucket, overriding the
    /// per-operation options.
    ///
    /// Behaves exactly like [`Self::get_bucket_request_payment`], except that the fields
    /// set in `options` take precedence over the client configuration for this single
    /// request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The get bucket request payment request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketRequestPaymentRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketRequestPaymentRequest {
    ///     bucket: Some("example-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_bucket_request_payment_with_options(&request, options).await {
    ///     Ok(get_bucket_request_payment_result) => {
    ///         // Handle the get bucket request payment result
    ///     }
    ///     Err(error) => {
    ///         // Handle the error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_request_payment_with_options(
        &self,
        request: &GetBucketRequestPaymentRequest,
        options: OperationOptions,
    ) -> Result<GetBucketRequestPaymentResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_request_payment(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_bucket_request_payment(output)
    }
}
