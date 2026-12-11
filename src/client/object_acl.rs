//! Client methods for object acl operations.

use std::future::Future;

use crate::OperationOptions;
use crate::models::{
    GetObjectAclRequest, GetObjectAclResult, PutObjectAclRequest, PutObjectAclResult,
};
use crate::transform;

impl super::Client {
    /// Retrieves the access control list (ACL) for an object in the OSS bucket.
    ///
    /// This method sends a GET request to the OSS server to retrieve the ACL
    /// for the specified object. It returns a `GetObjectAclResult` struct
    /// containing the ACL information.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::get_object_acl_with_options`] to override
    /// them for a single request.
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
    pub fn get_object_acl<'a>(
        &'a self,
        request: &'a GetObjectAclRequest,
    ) -> impl Future<Output = Result<GetObjectAclResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.get_object_acl_with_options(request, OperationOptions::default())
    }

    /// Retrieves the access control list (ACL) for an object in the OSS bucket,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::get_object_acl`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectAclRequest` struct that specifies the
    ///   bucket and key of the object.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetObjectAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectAclRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.get_object_acl_with_options(&request, options).await {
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
    pub async fn get_object_acl_with_options(
        &self,
        request: &GetObjectAclRequest,
        options: OperationOptions,
    ) -> Result<GetObjectAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_object_acl(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_get_object_acl(output)
    }
}

impl super::Client {
    /// Sets the access control list (ACL) for an object in the OSS bucket.
    ///
    /// This method sends a PUT request to the OSS server to update the ACL of
    /// the specified object.
    ///
    /// The request uses the retry and timeout settings from the client
    /// configuration. Call [`Self::put_object_acl_with_options`] to override
    /// them for a single request.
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
    pub fn put_object_acl<'a>(
        &'a self,
        request: &'a PutObjectAclRequest,
    ) -> impl Future<Output = Result<PutObjectAclResult, Box<dyn std::error::Error + Send + Sync>>>
    + Send
    + 'a {
        self.put_object_acl_with_options(request, OperationOptions::default())
    }

    /// Sets the access control list (ACL) for an object in the OSS bucket,
    /// overriding the per-operation options.
    ///
    /// Behaves exactly like [`Self::put_object_acl`], except that the fields
    /// set in `options` take precedence over the client configuration for this
    /// single request. Unset fields fall back to the client configuration.
    ///
    /// # Arguments
    ///
    /// * `request` - A `PutObjectAclRequest` struct that contains the
    ///   necessary parameters for the request.
    /// * `options` - The `OperationOptions` overriding the retry budget and the
    ///   read/write timeout of a single attempt.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutObjectAclRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::OperationOptions;
    /// # use std::time::Duration;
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
    /// let options = OperationOptions::default()
    ///     .with_retry_max_attempts(5)
    ///     .with_read_write_timeout(Duration::from_secs(30));
    ///
    /// match client.put_object_acl_with_options(&request, options).await {
    ///     Ok(result) => {
    ///         println!("Object ACL updated successfully: {:?}", result);
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Failed to update object ACL: {:?}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_object_acl_with_options(
        &self,
        request: &PutObjectAclRequest,
        options: OperationOptions,
    ) -> Result<PutObjectAclResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_put_object_acl(request)?;
        let output = self.inner.invoke_operation(input, options).await?;
        transform::to_put_object_acl(output)
    }
}
