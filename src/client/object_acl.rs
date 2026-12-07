//! Client methods for object acl operations.

use crate::models::{
    GetObjectAclRequest, GetObjectAclResult, PutObjectAclRequest, PutObjectAclResult,
};
use crate::transform;
use crate::OperationOptions;

impl super::Client {
    /// Retrieves the access control list (ACL) for an object in the OSS bucket.
    ///
    /// This method sends a GET request to the OSS server to retrieve the ACL
    /// for the specified object. It returns a `GetObjectAclResult` struct
    /// containing the ACL information.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectAclRequest` struct that specifies the
    ///   bucket and key of the object.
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
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_acl(&request).await {
    ///     Ok(result) => {
    ///         println!("ACL: {:?}", result.acl());
    ///         println!("Version ID: {:?}", result.version_id());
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
        let input = transform::from_get_object_acl(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_get_object_acl(output).await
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
    /// * `request` - A `PutObjectAclRequest` struct that contains the
    ///   necessary parameters for the request.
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
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutObjectAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectAclRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     object_acl: Some("public-read-write".to_string()),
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
        let input = transform::from_put_object_acl(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_put_object_acl(output)
    }
}
