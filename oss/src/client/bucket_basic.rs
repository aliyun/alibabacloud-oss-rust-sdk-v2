//! Client methods for bucket basic operations.

use crate::client::BodyDataReader;
use crate::models::{
    CreateBucketRequest, CreateBucketResult, DeleteBucketRequest, DeleteBucketResult,
    GetBucketInfoRequest, GetBucketInfoResult, ListObjectsV2Request, ListObjectsV2Result,
};
use crate::utils::{modify_request, update_content_length, update_content_md5};
use crate::{BodyContent, OperationInput, OperationOptions};
use urlencoding;

impl super::Client {
    /// Creates a new bucket.
    ///
    /// This method sends a PUT request to create a new bucket with the specified name and properties.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CreateBucketRequest` containing the bucket name and properties to create.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `CreateBucketResult` if the creation is
    /// successful, or an error if it fails. Note that:
    /// - Bucket names must be globally unique across all users of OSS
    /// - Bucket names must conform to specific naming rules
    /// - Creating a bucket that already exists will return an error
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::CreateBucketRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CreateBucketRequest {
    ///     bucket: "my-new-bucket".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.create_bucket(&request).await {
    ///     Ok(create_bucket_result) => {
    ///         println!("Bucket created successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to create bucket: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn create_bucket(
        &self,
        request: &CreateBucketRequest,
    ) -> Result<CreateBucketResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "CreateBucket".to_string(),
            method: http::Method::PUT,
            bucket: Some(request.bucket.clone()),
            body: Some(BodyContent::from_text(
                "<CreateBucketConfiguration></CreateBucketConfiguration>".to_string(),
                None,
            )),
            ..Default::default()
        };

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_length],
        )?;

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = CreateBucketResult::default();

        result.update_result(&output);

        Ok(result)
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
    ///     bucket: "my-bucket-to-delete".to_string(),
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
        let mut input = OperationInput {
            op_name: "DeleteBucket".to_string(),
            method: http::Method::DELETE,
            bucket: Some(request.bucket.clone()),
            ..Default::default()
        };

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![],
        )?;

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = DeleteBucketResult::default();

        result.update_result(&output);

        Ok(result)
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
    /// let request = GetBucketInfoRequest::new("my-bucket");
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
        let mut input = OperationInput {
            op_name: "GetBucketInfo".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            parameters: [("bucketInfo", "")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            headers: [("Content-Type", "application/octet-stream")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Default::default()
        };

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_md5],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let body_bytes = output.get_all_data().await?;
        let body_data = String::from_utf8_lossy(&body_bytes).into_owned();
        let mut result: GetBucketInfoResult = quick_xml::de::from_str(&body_data)?;

        result.update_result(&output);

        Ok(result)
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
    /// * `request` - A reference to a `ListObjectsV2Request` struct that
    ///   contains the request parameters.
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
    ///     bucket: "my-bucket".to_string(),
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
        let mut input = OperationInput {
            op_name: "ListObjectsV2".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            parameters: [("list-type", "2"), ("encoding-type", "url")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            headers: [("Content-Type", "application/octet-stream")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Default::default()
        };

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_md5],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        let mut result: ListObjectsV2Result = quick_xml::de::from_str(&data_str)?;

        result.update_result(&output);

        // Decode object keys and prefixes after XML deserialization
        for obj in &mut result.contents {
            if let Some(ref mut key) = obj.key {
                *key = urlencoding::decode(key)
                    .unwrap_or_else(|_| std::borrow::Cow::Borrowed(key))
                    .to_string();
            }
        }

        for prefix in &mut result.common_prefixes {
            prefix.prefix = urlencoding::decode(&prefix.prefix)
                .unwrap_or_else(|_| std::borrow::Cow::Borrowed(&prefix.prefix))
                .to_string();
        }

        Ok(result)
    }
}
