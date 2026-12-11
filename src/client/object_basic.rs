//! Client methods for object basic operations.

use crate::OperationOptions;
use crate::models::{
    CopyObjectRequest, CopyObjectResult, DeleteMultipleObjectsRequest, DeleteMultipleObjectsResult,
    DeleteObjectRequest, DeleteObjectResult, GetObjectMetaRequest, GetObjectMetaResult,
    GetObjectRequest, GetObjectResult, HeadObjectRequest, HeadObjectResult, PutObjectRequest,
    PutObjectResult,
};
use crate::transform;

impl super::Client {
    /// Uploads an object to the OSS bucket.
    ///
    /// # Arguments
    ///
    /// * `request` - The `PutObjectRequest` containing the necessary
    ///   information for the upload.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `PutObjectResult` if the upload is
    /// successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::PutObjectRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::RequestBody;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     body: Some(RequestBody::from_string("Content of the object")),
    ///     object_acl: Some("default".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_object(&request).await {
    ///     Ok(put_object_result) => {
    ///         println!("Object uploaded successfully: {:?}", put_object_result.etag());
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_object(
        &self,
        request: &PutObjectRequest,
    ) -> Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = transform::from_put_object(request)?;
        self.inner.detect_mime_type(&mut input);
        self.inner
            .observe_upload(&mut input, request.progress.clone());
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_put_object(output)
    }
}

impl super::Client {
    /// Retrieves an object from the OSS bucket.
    ///
    /// This method sends a GET request to the OSS API to retrieve the specified
    /// object. It takes an `GetObjectRequest` as input and returns a
    /// `Result` containing the `GetObjectResult` or an error implementing
    /// the `std::error::Error` trait.
    ///
    /// # Arguments
    ///
    /// * `request` - The `GetObjectRequest` specifying the bucket and key of
    ///   the object to retrieve.
    /// # Returns
    ///
    /// A `Result` containing the `GetObjectResult` if the object was retrieved
    /// successfully, or an error implementing the `std::error::Error` trait
    /// if an error occurred.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{GetObjectRequest, GetObjectResult};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object(&request).await {
    ///     Ok(_result) => {
    ///         // Object retrieved successfully
    ///         println!("Object retrieved successfully");
    ///     }
    ///     Err(err) => {
    ///         // Error occurred while retrieving the object
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_object(
        &self,
        request: &GetObjectRequest,
    ) -> Result<GetObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_object(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_get_object(output)
    }
}

impl super::Client {
    /// Retrieves the metadata of an object in the OSS bucket without returning the content.
    ///
    /// This method sends a HEAD request to the OSS API to retrieve the metadata
    /// of the specified object. It takes a `HeadObjectRequest` as input and returns a
    /// `Result` containing the `HeadObjectResult` or an error implementing
    /// the `std::error::Error` trait.
    ///
    /// # Arguments
    ///
    /// * `request` - The `HeadObjectRequest` specifying the bucket and key of
    ///   the object to retrieve metadata for.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `HeadObjectResult` if the metadata was retrieved
    /// successfully, or an error implementing the `std::error::Error` trait
    /// if an error occurred.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{HeadObjectRequest, HeadObjectResult};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = HeadObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.head_object(&request).await {
    ///     Ok(result) => {
    ///         // Metadata retrieved successfully
    ///         println!("Object content length: {:?}", result.content_length());
    ///         println!("Object ETag: {:?}", result.etag());
    ///     }
    ///     Err(err) => {
    ///         // Error occurred while retrieving the metadata
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn head_object(
        &self,
        request: &HeadObjectRequest,
    ) -> Result<HeadObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_head_object(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_head_object(output)
    }
}

impl super::Client {
    /// Deletes an object from the OSS bucket.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteObjectRequest` containing the necessary
    ///   information for the delete operation.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteObjectResult` if the delete is
    /// successful, or an error if it fails. Note that a successful deletion
    /// returns a 204 status code regardless of whether the object existed.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::DeleteObjectRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_object(&request).await {
    ///     Ok(delete_object_result) => {
    ///         println!("Object deleted successfully: {:?}", delete_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to delete object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_object(
        &self,
        request: &DeleteObjectRequest,
    ) -> Result<DeleteObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_object(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_delete_object(output)
    }
}

impl super::Client {
    /// Copies an object from one location to another within the same region.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CopyObjectRequest` containing the necessary
    ///   information for the copy operation.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `CopyObjectResult` if the copy is
    /// successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::CopyObjectRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CopyObjectRequest {
    ///     bucket: Some("target-bucket".to_string()),
    ///     key: Some("target-object".to_string()),
    ///     source_bucket: Some("source-bucket".to_string()),
    ///     source_key: Some("source-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.copy_object(&request).await {
    ///     Ok(copy_object_result) => {
    ///         println!("Object copied successfully: {:?}", copy_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to copy object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn copy_object(
        &self,
        request: &CopyObjectRequest,
    ) -> Result<CopyObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_copy_object(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_copy_object(output).await
    }
}

impl super::Client {
    /// Deletes multiple objects from the OSS bucket.
    ///
    /// # Arguments
    ///
    /// * `request` - The `DeleteMultipleObjectsRequest` containing the bucket
    ///   name and object keys to delete.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `DeleteMultipleObjectsResult` if the
    /// operation is successful, or a boxed `dyn std::error::Error` if an error
    /// occurs.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{Delete, DeleteMultipleObjectsRequest, ObjectIdentifier};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteMultipleObjectsRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     delete: Some(Delete {
    ///         objects: vec![
    ///             ObjectIdentifier {
    ///                 key: "obj1".to_string(),
    ///                 ..Default::default()
    ///             },
    ///             ObjectIdentifier {
    ///                 key: "obj2".to_string(),
    ///                 ..Default::default()
    ///             },
    ///         ],
    ///         ..Default::default()
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.delete_multiple_objects(&request).await {
    ///     Ok(result) => {
    ///         // handle result
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn delete_multiple_objects(
        &self,
        request: &DeleteMultipleObjectsRequest,
    ) -> Result<DeleteMultipleObjectsResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_delete_multiple_objects(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_delete_multiple_objects(output).await
    }
}

impl super::Client {
    /// Retrieves the metadata for an object in the OSS bucket.
    ///
    /// This method sends a GET request to the OSS server to retrieve the metadata
    /// for the specified object. It returns a `GetObjectMetaResult` struct
    /// containing the metadata information.
    ///
    /// # Arguments
    ///
    /// * `request` - A `GetObjectMetaRequest` struct that
    ///   specifies the bucket and key of the object.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `GetObjectMetaResult` on success, or a boxed
    /// `dyn std::error::Error` on failure.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetObjectMetaRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectMetaRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_meta(&request).await {
    ///     Ok(result) => {
    ///         println!("Content Length: {:?}", result.content_length());
    ///         println!("ETag: {:?}", result.etag());
    ///     }
    ///     Err(err) => {
    ///         eprintln!("Error: {}", err);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn get_object_meta(
        &self,
        request: &GetObjectMetaRequest,
    ) -> Result<GetObjectMetaResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = transform::from_get_object_meta(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_get_object_meta(output)
    }
}
