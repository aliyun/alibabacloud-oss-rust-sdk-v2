//! Client methods for object acl operations.

use crate::client::BodyDataReader;
use crate::models::{
    GetObjectAclRequest, GetObjectAclResult, PutObjectAclRequest, PutObjectAclResult,
};
use crate::utils::modify_request;
use crate::{OperationInput, OperationOptions};

impl super::Client {
    /// Retrieves the access control list (ACL) for an object in the OSS bucket.
    ///
    /// This method sends a GET request to the OSS server to retrieve the ACL
    /// for the specified object. It returns a `GetObjectAclResult` struct
    /// containing the ACL information.
    ///
    /// # Arguments
    ///
    /// * `request` - A reference to a `GetObjectAclRequest` struct that
    ///   specifies the bucket and key of the object.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `GetObjectAclResult` on success, or a boxed
    /// `dyn std::error::Error` on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetObjectAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectAclRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_acl(&request).await {
    ///     Ok(result) => {
    ///         println!("ACL: {:?}", result.acl);
    ///         println!("Version ID: {:?}", result.version_id);
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_object_acl(
        &self,
        request: &GetObjectAclRequest,
    ) -> Result<GetObjectAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "GetObjectAcl".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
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
        let mut result: GetObjectAclResult = quick_xml::de::from_str(&data_str)?;

        result.update_result(&output);

        Ok(result)
    }
}

impl super::Client {
    /// Sets the access control list (ACL) for an object in the OSS bucket.
    ///
    /// This method sends a PUT request to the OSS server to update the ACL of
    /// the specified object.
    ///
    /// # Arguments
    ///
    /// * `request` - A reference to a `PutObjectAclRequest` struct that
    ///   contains the necessary parameters for the request.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing a `PutObjectAclResult` struct if the
    /// operation is successful, or a boxed `dyn std::error::Error` trait object
    /// if an error occurs.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{GetObjectRequest, GetObjectResult, PutObjectAclRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;

    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectAclRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     acl: "public-read-write".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_object_acl(&request).await {
    ///     Ok(result) => {
    ///         println!("Object ACL updated successfully: {:?}", result);
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to update object ACL: {:?}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_object_acl(
        &self,
        request: &PutObjectAclRequest,
    ) -> Result<PutObjectAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "PutObjectAcl".to_string(),
            method: http::Method::PUT,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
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

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = PutObjectAclResult::default();

        result.update_result(&output);

        Ok(result)
    }
}
