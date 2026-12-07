//! Client methods for bucket basic operations.

use crate::models::{
    DeleteBucketRequest, DeleteBucketResult, GetBucketInfoRequest, GetBucketInfoResult,
    ListObjectsV2Request, ListObjectsV2Result, PutBucketRequest, PutBucketResult,
};
use crate::transform;
use crate::OperationOptions;

impl super::Client {
    /// Creates a new bucket (the `PutBucket` operation).
    ///
    /// This method sends a PUT request to create a new bucket with the specified name and properties.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutBucketRequest` containing the bucket name and properties to create.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutBucketResult` if the creation is
    /// successful, or an error if it fails. Note that:
    /// - Bucket names must be globally unique across all users of OSS
    /// - Bucket names must conform to specific naming rules
    /// - Creating a bucket that already exists will return an error
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutBucketRequest {
    ///     bucket: Some("my-new-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_bucket(&request).await {
    ///     Ok(put_bucket_result) => {
    ///         println!("Bucket created successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to create bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_bucket(
        &self,
        request: &PutBucketRequest,
    ) -> Result<PutBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_bucket(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_put_bucket(output)
    }
}

impl super::Client {
    /// Deletes a bucket.
    ///
    /// This method sends a DELETE request to delete a bucket. Only the bucket owner
    /// has permission to delete the bucket. OSS does not allow deleting a non-empty bucket.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteBucketRequest` containing the bucket name to delete.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteBucketResult` if the deletion is
    /// successful, or an error if it fails. Note that:
    /// - If the bucket does not exist, a 404 error will be returned
    /// - If the bucket is not empty, a 409 error will be returned
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteBucketRequest {
    ///     bucket: Some("my-bucket-to-delete".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_bucket(&request).await {
    ///     Ok(delete_bucket_result) => {
    ///         println!("Bucket deleted successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to delete bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_bucket(
        &self,
        request: &DeleteBucketRequest,
    ) -> Result<DeleteBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_bucket(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_delete_bucket(output)
    }
}

impl super::Client {
    /// Retrieves information about a bucket.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetBucketInfoRequest` object containing the bucket
    ///   name.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `GetBucketInfoResult` if successful,
    /// or a boxed `dyn std::error::Error` if an error occurs.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetBucketInfoRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetBucketInfoRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_bucket_info(&request).await {
    ///     Ok(bucket_info) => {
    ///         // Handle bucket info
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_bucket_info(
        &self,
        request: &GetBucketInfoRequest,
    ) -> Result<GetBucketInfoResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_bucket_info(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_get_bucket_info(output).await
    }
}

impl super::Client {
    /// Lists objects in a bucket using the ListObjectsV2 API.
    ///
    /// This method sends a GET request to the server with the specified
    /// parameters and headers. It returns a `Result` containing the
    /// deserialized `ListObjectsV2Result` or an error.
    ///
    /// # Arguments
    ///
    /// * `request` - A `ListObjectsV2Request` struct that contains the request
    ///   parameters.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListObjectsV2Request;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListObjectsV2Request {
    ///     bucket: Some("my-bucket".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_objects_v2(&request).await {
    ///     Ok(result) => {
    ///         // Handle result
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_objects_v2(
        &self,
        request: &ListObjectsV2Request,
    ) -> Result<ListObjectsV2Result, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_list_objects_v2(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_list_objects_v2(output).await
    }
}
