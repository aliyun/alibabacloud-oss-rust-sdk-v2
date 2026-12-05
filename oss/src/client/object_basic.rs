//! Client methods for object basic operations.

use crate::client::BodyDataReader;
use crate::models::{
    CopyObjectRequest, CopyObjectResult, DeleteMultipleObjectsRequest, DeleteMultipleObjectsResult,
    DeleteObjectRequest, DeleteObjectResult, GetObjectMetaRequest, GetObjectMetaResult,
    GetObjectRequest, GetObjectResult, HeadObjectRequest, HeadObjectResult, PutObjectRequest,
    PutObjectResult,
};
use crate::utils::{modify_request, update_content_length, update_content_md5};
use crate::{BodyContent, OperationInput, OperationOptions};
use serde::Deserialize;

// Structure for parsing XML response from body
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct CopyObjectResponseBody {
    #[serde(rename = "ETag")]
    pub etag: Option<String>,

    #[serde(rename = "LastModified")]
    pub last_modified: Option<String>,
}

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
    /// # use alibabacloud_oss_sdk_rust_v2::models::{GetObjectRequest, GetObjectResult, PutObjectAclRequest, PutObjectRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::BodyContent;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = PutObjectRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     body: Some(BodyContent::from_text("Content of the object".to_string(), None)),
    ///     object_acl: "default".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.put_object(request).await {
    ///     Ok(put_object_result) => {
    ///         println!("Object uploaded successfully: {:?}", put_object_result);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload object: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn put_object(
        &self,
        request: PutObjectRequest,
    ) -> Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>> {
        let headers = request.header_map();
        let queries = request.query_map();
        let bucket = request.bucket.clone();
        let key = request.key.clone();

        let mut input = OperationInput {
            op_name: "PutObject".to_string(),
            method: http::Method::PUT,
            bucket: Some(bucket),
            key: Some(key),
            body: request.body, // Move body from request
            ..Default::default()
        };

        modify_request(&mut input, headers, queries, vec![update_content_length])?;

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = PutObjectResult::default();

        result.update_result(&output);

        Ok(result)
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
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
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
        let mut input = OperationInput {
            op_name: "GetObject".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            ..Default::default()
        };

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_md5],
        )?;

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = GetObjectResult::default();

        result.update_result(&output);

        result.body = output.body;

        Ok(result)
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
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.head_object(&request).await {
    ///     Ok(result) => {
    ///         // Metadata retrieved successfully
    ///         println!("Object content length: {:?}", result.content_length);
    ///         println!("Object ETag: {:?}", result.etag);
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
        let mut input = OperationInput {
            op_name: "HeadObject".to_string(),
            method: http::Method::HEAD,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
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

        let mut result = HeadObjectResult::default();

        result.update_result(&output);

        Ok(result)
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
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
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
        let mut input = OperationInput {
            op_name: "DeleteObject".to_string(),
            method: http::Method::DELETE,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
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

        let mut result = DeleteObjectResult::default();

        result.update_result(&output);

        Ok(result)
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
    ///     bucket: "target-bucket".to_string(),
    ///     key: "target-object".to_string(),
    ///     copy_source: "/source-bucket/source-object".to_string(),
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
        let mut input = OperationInput {
            op_name: "CopyObject".to_string(),
            method: http::Method::PUT,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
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

        let mut result: CopyObjectResult = Default::default();

        // First update result with headers and other common fields
        result.update_result(&output);

        // Then parse the XML response body if it exists and merge with header values
        let body_bytes = output.get_all_data().await?;
        let body_data = String::from_utf8_lossy(&body_bytes).into_owned();
        if !body_data.trim().is_empty() {
            // Parse the XML response
            if let Ok(parsed_result) = quick_xml::de::from_str::<CopyObjectResponseBody>(&body_data)
            {
                // Only update fields that might come from the XML body
                if parsed_result.etag.is_some() {
                    result.etag = parsed_result.etag;
                }
                if parsed_result.last_modified.is_some() {
                    result.last_modified = parsed_result.last_modified;
                }
            }
        }

        Ok(result)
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
    /// # use alibabacloud_oss_sdk_rust_v2::models::{DeleteMultipleObjectsRequest, DeleteObject, GetObjectAclRequest};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = DeleteMultipleObjectsRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     objects: vec![
    ///         DeleteObject {
    ///             key: "obj1".to_string(),
    ///             ..Default::default()
    ///         },
    ///         DeleteObject {
    ///             key: "obj2".to_string(),
    ///             ..Default::default()
    ///         },
    ///     ],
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
        let mut input = OperationInput {
            op_name: "DeleteMultipleObjects".to_string(),
            method: http::Method::POST,
            bucket: Some(request.bucket.clone()),
            parameters: [("delete", ""), ("encoding-type", "url")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            headers: [("Content-Type", "application/octet-stream")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Default::default()
        };

        input.body = Some(BodyContent::from_text(
            quick_xml::se::to_string_with_root("Delete", &request)?,
            None, // MD5 will be calculated automatically for Text
        ));

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_md5, update_content_length],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        // In quiet mode the service returns an empty body.
        let mut result: DeleteMultipleObjectsResult = if data_str.trim().is_empty() {
            DeleteMultipleObjectsResult::default()
        } else {
            quick_xml::de::from_str(&data_str)?
        };

        result.update_result(&output);

        // Decode object keys in the result after XML deserialization
        for deleted_obj in &mut result.deleted_objects {
            deleted_obj.key = urlencoding::decode(&deleted_obj.key)
                .unwrap_or_else(|_| std::borrow::Cow::Borrowed(&deleted_obj.key))
                .to_string();
        }

        Ok(result)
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
    /// * `request` - A reference to a `GetObjectMetaRequest` struct that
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
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.get_object_meta(&request).await {
    ///     Ok(result) => {
    ///         println!("Content Length: {:?}", result.content_length);
    ///         println!("ETag: {:?}", result.etag);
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
        let mut input = OperationInput {
            op_name: "GetObjectMeta".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            parameters: [("objectMeta", "")]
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

        // let mut result: GetObjectMetaResult =
        //     quick_xml::de::from_str(output.body.clone().unwrap_or_default().as_str())?;

        let mut result: GetObjectMetaResult = GetObjectMetaResult::default();

        result.update_result(&output);

        println!("GetObjectMetaResult result {:?}", result);
        Ok(result)
    }
}
