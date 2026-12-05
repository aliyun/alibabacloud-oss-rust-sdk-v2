//! Client methods for object multipart operations.

use crate::client::BodyDataReader;
use crate::models::{
    AbortMultipartUploadRequest, AbortMultipartUploadResult, CompleteMultipartUploadRequest,
    CompleteMultipartUploadResult, InitiateMultipartUploadRequest, InitiateMultipartUploadResult,
    ListMultipartUploadsRequest, ListMultipartUploadsResult, ListPartsRequest, ListPartsResult,
    UploadPartCopyRequest, UploadPartCopyResult, UploadPartRequest, UploadPartResult,
};
use crate::utils::{modify_request, update_content_length};
use crate::{BodyContent, OperationInput, OperationOptions};
use urlencoding;

impl super::Client {
    /// Initiates a multipart upload to the OSS bucket.
    ///
    /// This method sends a POST request with the `?uploads` parameter to notify OSS
    /// to initialize a multipart upload event. It returns an UploadId that uniquely
    /// identifies this multipart upload event, which is used in subsequent operations
    /// such as uploading parts and completing the multipart upload.
    ///
    /// # Arguments
    ///
    /// * `request` - The `InitiateMultipartUploadRequest` containing the necessary
    ///   information for the multipart upload initialization.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `InitiateMultipartUploadResult` if the
    /// operation is successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::InitiateMultipartUploadRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = InitiateMultipartUploadRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.initiate_multipart_upload(&request).await {
    ///     Ok(initiate_result) => {
    ///         println!("Multipart upload initiated successfully: {:?}", initiate_result.upload_id);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to initiate multipart upload: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn initiate_multipart_upload(
        &self,
        request: &InitiateMultipartUploadRequest,
    ) -> Result<InitiateMultipartUploadResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "InitiateMultipartUpload".to_string(),
            method: http::Method::POST,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            parameters: [("uploads", "")] // This is required to indicate multipart upload initiation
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

        // Parse the XML response body
        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        let result: InitiateMultipartUploadResult = quick_xml::de::from_str(&data_str)?;

        // Update the common fields from the response
        let mut mutable_result = result;
        mutable_result.update_result(&output);

        Ok(mutable_result)
    }
}

impl super::Client {
    /// Uploads a part to the OSS bucket as part of a multipart upload.
    ///
    /// This method sends a PUT request with the part number and upload ID parameters
    /// to upload a part of the object as part of a multipart upload. The part number
    /// must be between 1 and 10000. Each upload of the same part number will overwrite
    /// the previous data.
    ///
    /// # Arguments
    ///
    /// * `request` - The `UploadPartRequest` containing the necessary information
    ///   for the part upload, including bucket, key, part number, upload ID, and the part data.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `UploadPartResult` if the upload is
    /// successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::UploadPartRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::BodyContent;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let part_data = b"Content of the part to upload";
    /// let request = UploadPartRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     part_number: 1,  // part number must be between 1 and 10000
    ///     upload_id: "upload-id-from-initiate-multipart-upload".to_string(),
    ///     body: Some(BodyContent::from_bytes(part_data.to_vec(), None)),
    ///     ..Default::default()
    /// };
    ///
    /// match client.upload_part(request).await {
    ///     Ok(upload_part_result) => {
    ///         println!("Part uploaded successfully: {:?}", upload_part_result.etag);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload part: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn upload_part(
        &self,
        request: UploadPartRequest,
    ) -> Result<UploadPartResult, Box<dyn std::error::Error + Send + Sync>> {
        let headers = request.header_map();
        let queries = request.query_map();
        let bucket = request.bucket.clone();
        let key = request.key.clone();

        let mut input = OperationInput {
            op_name: "UploadPart".to_string(),
            method: http::Method::PUT,
            bucket: Some(bucket),
            key: Some(key),
            body: request.body,
            parameters: [
                ("partNumber", request.part_number.to_string()),
                ("uploadId", request.upload_id.clone()),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
            ..Default::default()
        };

        modify_request(&mut input, headers, queries, vec![update_content_length])?;

        let output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        let mut result = UploadPartResult::default();

        result.update_result(&output);

        Ok(result)
    }
}

impl super::Client {
    /// Uploads a part by copying data from an existing object.
    ///
    /// This method copies data from a source object to upload a part of a multipart upload.
    /// It sends a PUT request with the part number and upload ID parameters, along with
    /// the x-oss-copy-source header specifying the source object to copy from.
    ///
    /// # Arguments
    ///
    /// * `request` - The `UploadPartCopyRequest` containing the necessary information
    ///   for the part copy operation, including destination bucket/key, part number,
    ///   upload ID, and source object specification.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `UploadPartCopyResult` if the copy is
    /// successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::UploadPartCopyRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = UploadPartCopyRequest {
    ///     bucket: "destination-bucket".to_string(),
    ///     key: "destination-object".to_string(),
    ///     part_number: 1,  // part number must be between 1 and 10000
    ///     upload_id: "upload-id-from-initiate-multipart-upload".to_string(),
    ///     copy_source: "/source-bucket/source-object".to_string(),
    ///     copy_source_range: Some("bytes=0-1048575".to_string()), // Copy first 1MB
    ///     ..Default::default()
    /// };
    ///
    /// match client.upload_part_copy(&request).await {
    ///     Ok(upload_part_copy_result) => {
    ///         println!("Part copied successfully: {:?}", upload_part_copy_result.etag);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to copy part: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn upload_part_copy(
        &self,
        request: &UploadPartCopyRequest,
    ) -> Result<UploadPartCopyResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "UploadPartCopy".to_string(),
            method: http::Method::PUT,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            parameters: [
                ("partNumber", request.part_number.to_string()),
                ("uploadId", request.upload_id.clone()),
            ]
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

        let body_bytes = output.get_all_data().await?;
        let body_data = String::from_utf8_lossy(&body_bytes).into_owned();
        let result: UploadPartCopyResult = quick_xml::de::from_str(&body_data)?;

        // Update the common fields from the response
        let mut mutable_result = result;
        mutable_result.update_result(&output);

        Ok(mutable_result)
    }
}

impl super::Client {
    /// Lists all parts of a multipart upload.
    ///
    /// This method sends a GET request with the upload ID parameter to list
    /// all parts that have been successfully uploaded for a specific multipart
    /// upload. The results are sorted in ascending order by part number.
    ///
    /// # Arguments
    ///
    /// * `request` - The `ListPartsRequest` containing the necessary information
    ///   for listing parts, including bucket, key, and upload ID.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `ListPartsResult` if the operation
    /// is successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListPartsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListPartsRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     upload_id: "upload-id-from-initiate-multipart-upload".to_string(),
    ///     max_parts: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_parts(&request).await {
    ///     Ok(result) => {
    ///         println!("Found {} parts", result.parts.len());
    ///         for part in result.parts {
    ///             println!("Part {}: ETag={}, Size={} bytes",
    ///                      part.part_number, part.etag, part.size);
    ///         }
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to list parts: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_parts(
        &self,
        request: &ListPartsRequest,
    ) -> Result<ListPartsResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "ListParts".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            parameters: [
                ("uploadId", request.upload_id.clone()),
                ("encoding-type", "url".to_string()),
            ]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
            ..Default::default()
        };

        // Add optional parameters
        if let Some(max_parts) = request.max_parts {
            input
                .parameters
                .insert("max-parts".to_string(), max_parts.to_string());
        }
        if let Some(part_number_marker) = request.part_number_marker {
            input.parameters.insert(
                "part-number-marker".to_string(),
                part_number_marker.to_string(),
            );
        }
        if let Some(encoding_type) = &request.encoding_type {
            input
                .parameters
                .insert("encoding-type".to_string(), encoding_type.clone());
        }

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        // Parse the XML response body
        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        let mut result: ListPartsResult = quick_xml::de::from_str(&data_str)?;

        // Update the common fields from the response
        result.update_result(&output);

        // Decode object keys after XML deserialization
        if let Some(ref mut key) = result.key {
            *key = urlencoding::decode(key)
                .unwrap_or_else(|_| std::borrow::Cow::Borrowed(key))
                .to_string();
        }

        Ok(result)
    }
}

impl super::Client {
    /// Completes a multipart upload to the OSS bucket.
    ///
    /// This method sends a POST request with the upload ID parameter to complete
    /// a multipart upload. It takes a list of parts (with their part numbers and ETags)
    /// and combines them into a single object.
    ///
    /// # Arguments
    ///
    /// * `request` - The `CompleteMultipartUploadRequest` containing the necessary
    ///   information for the multipart upload completion, including bucket, key,
    ///   upload ID, and the list of parts to combine.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `CompleteMultipartUploadResult` if the
    /// operation is successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::{CompleteMultipartUploadRequest, CompleteMultipartUploadPart};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CompleteMultipartUploadRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     upload_id: "upload-id-from-initiate-multipart-upload".to_string(),
    ///     parts: vec![
    ///         CompleteMultipartUploadPart {
    ///             part_number: 1,
    ///             etag: "\"3349DC700140D7F86A0784842780****\"".to_string(),
    ///         },
    ///         CompleteMultipartUploadPart {
    ///             part_number: 2,
    ///             etag: "\"8EFDA8BE206636A695359836FE0A****\"".to_string(),
    ///         },
    ///     ],
    ///     ..Default::default()
    /// };
    ///
    /// match client.complete_multipart_upload(&request).await {
    ///     Ok(result) => {
    ///         println!("Multipart upload completed: {:?}", result.etag);
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to complete multipart upload: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn complete_multipart_upload(
        &self,
        request: &CompleteMultipartUploadRequest,
    ) -> Result<CompleteMultipartUploadResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "CompleteMultipartUpload".to_string(),
            method: http::Method::POST,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            parameters: [("uploadId", request.upload_id.clone())]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            headers: [("Content-Type", "application/octet-stream")]
                .iter()
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect(),
            ..Default::default()
        };

        // Serialize the parts as XML body
        let xml_body = quick_xml::se::to_string_with_root("CompleteMultipartUpload", request)?;

        input.body = Some(BodyContent::from_text(xml_body, None));

        modify_request(
            &mut input,
            request.header_map(),
            request.query_map(),
            vec![update_content_length],
        )?;

        let mut output = self
            .invoke_operation(&input, OperationOptions::default())
            .await?;

        // Parse the XML response
        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        let result: CompleteMultipartUploadResult = quick_xml::de::from_str(&data_str)?;

        // Update the common fields from the response
        let mut mutable_result = result;
        mutable_result.update_result(&output);

        Ok(mutable_result)
    }
}

impl super::Client {
    /// Aborts a multipart upload and deletes the corresponding part data.
    ///
    /// This method sends a DELETE request with the upload ID parameter to cancel
    /// a multipart upload event and delete the associated part data. This operation
    /// is useful when you want to cancel an in-progress multipart upload and clean
    /// up the uploaded parts to avoid storage charges.
    ///
    /// # Arguments
    ///
    /// * `request` - The `AbortMultipartUploadRequest` containing the necessary
    ///   information for aborting the multipart upload, including bucket, key,
    ///   and the upload ID to abort.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `AbortMultipartUploadResult` if the
    /// operation is successful, or an error if it fails. Note that if the upload
    /// has already been completed, this operation will return a NoSuchUpload error.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::AbortMultipartUploadRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = AbortMultipartUploadRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     key: "my-object".to_string(),
    ///     upload_id: "upload-id-from-initiate-multipart-upload".to_string(),
    ///     ..Default::default()
    /// };
    ///
    /// match client.abort_multipart_upload(&request).await {
    ///     Ok(result) => {
    ///         println!("Multipart upload aborted successfully");
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to abort multipart upload: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn abort_multipart_upload(
        &self,
        request: &AbortMultipartUploadRequest,
    ) -> Result<AbortMultipartUploadResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "AbortMultipartUpload".to_string(),
            method: http::Method::DELETE,
            bucket: Some(request.bucket.clone()),
            key: Some(request.key.clone()),
            parameters: [("uploadId", request.upload_id.clone())]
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

        let mut result = AbortMultipartUploadResult::default();

        result.update_result(&output);

        Ok(result)
    }
}

impl super::Client {
    /// Lists all in-progress multipart uploads in the specified bucket.
    ///
    /// This method sends a GET request with the `?uploads` parameter to list
    /// all multipart upload events that have been initialized but not yet
    /// completed (Complete) or aborted (Abort).
    ///
    /// # Arguments
    ///
    /// * `request` - The `ListMultipartUploadsRequest` containing the necessary
    ///   information for listing multipart uploads, including bucket and optional
    ///   filtering parameters.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `ListMultipartUploadsResult` if the
    /// operation is successful, or an error if it fails.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use alibabacloud_oss_sdk_rust_v2::models::ListMultipartUploadsRequest;
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = ListMultipartUploadsRequest {
    ///     bucket: "my-bucket".to_string(),
    ///     max_uploads: Some(100),
    ///     prefix: Some("my-prefix".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_multipart_uploads(&request).await {
    ///     Ok(result) => {
    ///         println!("Found {} in-progress uploads", result.uploads.len());
    ///         for upload in result.uploads {
    ///             println!("Upload ID: {}, Key: {}, Initiated: {:?}",
    ///                      upload.upload_id, upload.key, upload.initiated);
    ///         }
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to list multipart uploads: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn list_multipart_uploads(
        &self,
        request: &ListMultipartUploadsRequest,
    ) -> Result<ListMultipartUploadsResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = OperationInput {
            op_name: "ListMultipartUploads".to_string(),
            method: http::Method::GET,
            bucket: Some(request.bucket.clone()),
            parameters: [("uploads", ""), ("encoding-type", "url")] // This is required to indicate multipart uploads listing and to enable URL encoding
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

        // Parse the XML response body
        let body_data = output.get_all_data().await?;
        let data_str = String::from_utf8_lossy(&body_data);
        let mut result: ListMultipartUploadsResult = quick_xml::de::from_str(&data_str)?;

        // Update the common fields from the response
        result.update_result(&output);

        // Decode object keys after XML deserialization
        for upload in &mut result.uploads {
            upload.key = urlencoding::decode(&upload.key)
                .unwrap_or_else(|_| std::borrow::Cow::Borrowed(&upload.key))
                .to_string();
        }

        Ok(result)
    }
}
