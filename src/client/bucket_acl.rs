//! Client methods for bucket acl operations.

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
    pub async fn get_bucket_acl(
        &self,
        request: &GetBucketAclRequest,
    ) -> Result<GetBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_acl(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_get_bucket_acl(output).await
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
    pub async fn put_bucket_acl(
        &self,
        request: &PutBucketAclRequest,
    ) -> Result<PutBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket_acl(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_put_bucket_acl(output)
    }
}
