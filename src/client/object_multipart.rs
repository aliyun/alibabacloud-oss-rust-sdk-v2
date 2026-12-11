//! Client methods for object multipart operations.

use crate::OperationOptions;
use crate::models::{
    AbortMultipartUploadRequest, AbortMultipartUploadResult, CompleteMultipartUploadRequest,
    CompleteMultipartUploadResult, InitiateMultipartUploadRequest, InitiateMultipartUploadResult,
    ListMultipartUploadsRequest, ListMultipartUploadsResult, ListPartsRequest, ListPartsResult,
    UploadPartCopyRequest, UploadPartCopyResult, UploadPartRequest, UploadPartResult,
};
use crate::transform;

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
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.initiate_multipart_upload(&request).await {
    ///     Ok(initiate_result) => {
    ///         println!("Multipart upload initiated successfully: {:?}", initiate_result.upload_id());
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
        let mut input = transform::from_initiate_multipart_upload(request)?;
        self.inner.detect_mime_type(&mut input);
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_initiate_multipart_upload(output).await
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
    /// # use alibabacloud_oss_sdk_rust_v2::RequestBody;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let part_data = b"Content of the part to upload";
    /// let request = UploadPartRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     part_number: Some(1),  // part number must be between 1 and 10000
    ///     upload_id: Some("upload-id-from-initiate-multipart-upload".to_string()),
    ///     body: Some(RequestBody::from_bytes(part_data.to_vec())),
    ///     ..Default::default()
    /// };
    ///
    /// match client.upload_part(&request).await {
    ///     Ok(upload_part_result) => {
    ///         println!("Part uploaded successfully: {:?}", upload_part_result.etag());
    ///     }
    ///     Err(error) => {
    ///         eprintln!("Failed to upload part: {}", error);
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn upload_part(
        &self,
        request: &UploadPartRequest,
    ) -> Result<UploadPartResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut input = transform::from_upload_part(request)?;
        self.inner
            .observe_upload(&mut input, request.progress.clone());
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_upload_part(output)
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
    ///     bucket: Some("destination-bucket".to_string()),
    ///     key: Some("destination-object".to_string()),
    ///     part_number: Some(1),  // part number must be between 1 and 10000
    ///     upload_id: Some("upload-id-from-initiate-multipart-upload".to_string()),
    ///     source_bucket: Some("source-bucket".to_string()),
    ///     source_key: Some("source-object".to_string()),
    ///     copy_source_range: Some("bytes=0-1048575".to_string()), // Copy first 1MB
    ///     ..Default::default()
    /// };
    ///
    /// match client.upload_part_copy(&request).await {
    ///     Ok(upload_part_copy_result) => {
    ///         println!("Part copied successfully: {:?}", upload_part_copy_result.etag());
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
        let input = transform::from_upload_part_copy(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_upload_part_copy(output).await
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
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     upload_id: Some("upload-id-from-initiate-multipart-upload".to_string()),
    ///     max_parts: Some(100),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_parts(&request).await {
    ///     Ok(result) => {
    ///         println!("Found {} parts", result.parts().len());
    ///         for part in result.parts() {
    ///             println!("Part {:?}: ETag={:?}, Size={:?} bytes",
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
        let input = transform::from_list_parts(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_list_parts(output).await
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
    /// # use alibabacloud_oss_sdk_rust_v2::models::{CompleteMultipartUpload, CompleteMultipartUploadRequest, Part};
    /// # use alibabacloud_oss_sdk_rust_v2::client::Client;
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = CompleteMultipartUploadRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     upload_id: Some("upload-id-from-initiate-multipart-upload".to_string()),
    ///     complete_multipart_upload: Some(CompleteMultipartUpload {
    ///         parts: vec![
    ///             Part {
    ///                 part_number: Some(1),
    ///                 etag: Some("\"3349DC700140D7F86A0784842780****\"".to_string()),
    ///                 ..Default::default()
    ///             },
    ///             Part {
    ///                 part_number: Some(2),
    ///                 etag: Some("\"8EFDA8BE206636A695359836FE0A****\"".to_string()),
    ///                 ..Default::default()
    ///             },
    ///         ],
    ///     }),
    ///     ..Default::default()
    /// };
    ///
    /// match client.complete_multipart_upload(&request).await {
    ///     Ok(result) => {
    ///         println!("Multipart upload completed: {:?}", result.etag());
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
        let input = transform::from_complete_multipart_upload(request)?;
        let has_callback = input.headers.get("x-oss-callback").is_some();
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_complete_multipart_upload(output, has_callback)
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
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     upload_id: Some("upload-id-from-initiate-multipart-upload".to_string()),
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
        let input = transform::from_abort_multipart_upload(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_abort_multipart_upload(output)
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
    ///     bucket: Some("my-bucket".to_string()),
    ///     max_uploads: Some(100),
    ///     prefix: Some("my-prefix".to_string()),
    ///     ..Default::default()
    /// };
    ///
    /// match client.list_multipart_uploads(&request).await {
    ///     Ok(result) => {
    ///         println!("Found {} in-progress uploads", result.uploads().len());
    ///         for upload in result.uploads() {
    ///             println!("Upload ID: {:?}, Key: {:?}, Initiated: {:?}",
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
        let input = transform::from_list_multipart_uploads(request)?;
        let output = self
            .inner
            .invoke_operation(input, OperationOptions::default())
            .await?;
        transform::to_list_multipart_uploads(output).await
    }
}
