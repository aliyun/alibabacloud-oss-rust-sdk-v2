//! Client methods for bucket acl operations.

use crate::client::BodyDataReader;
use crate::models::{
    GetBucketAclRequest, GetBucketAclResult, PutBucketAclRequest, PutBucketAclResult,
};
use crate::utils::{modify_request, update_content_length};
use crate::{OperationInput, OperationOptions};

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
    /// let request = GetBucketAclRequest::new("my-bucket");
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
        let mut input = OperationInput {
            op_name: "GetBucketAcl".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            parameters: [("acl", "")]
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
            vec![],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        let mut result: GetBucketAclResult = quick_xml::de::from_str(&data_str)?;

        result.update_result(&output);

        Ok(result)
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
    /// * `request` - A reference to a `PutBucketAclRequest` object containing
    ///   the necessary information for the operation.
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
    /// let request = PutBucketAclRequest::new("my-bucket", "public-read");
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
        let mut input = OperationInput {
            op_name: "PutBucketAcl".to_string(),
            method: http::Method::PUT,
            bucket: Some(request.bucket.clone()),
            parameters: [("acl", "")]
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
            vec![update_content_length],
        )?;

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = PutBucketAclResult::default();

        result.update_result(&output);

        Ok(result)
    }
}
