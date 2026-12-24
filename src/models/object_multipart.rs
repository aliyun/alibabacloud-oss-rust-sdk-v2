//! Multipart upload operations.

use super::RequestCommon;
use crate::models::CommonPrefix;
use crate::utils::option_time_rfc3339_serde;
use crate::{ByteContent, Headers, ProgressCallback};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

// ===== initiate_multipart_upload =====

/// Request for [`Client::initiate_multipart_upload`](crate::client::Client::initiate_multipart_upload).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::InitiateMultipartUploadRequest;
///
/// let request = InitiateMultipartUploadRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct InitiateMultipartUploadRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The caching behavior of the web page when the object is downloaded.
    pub cache_control: Option<String>,
    /// The method that is used to access the object.
    pub content_disposition: Option<String>,
    /// The method that is used to encode the object.
    pub content_encoding: Option<String>,
    /// The expiration time of the cache in UTC.
    pub expires: Option<String>,
    /// Specifies whether the object that is uploaded by calling the InitiateMultipartUpload
    /// operation overwrites an existing object that has the same name.
    /// Valid values: true and false
    pub forbid_overwrite: Option<String>,
    /// The encryption method on the server side when an object is created.
    /// Valid values: AES256, KMS, SM4.
    pub server_side_encryption: Option<String>,
    /// The server-side data encryption algorithm. Valid value: SM4.
    /// If this option is not specified, the object uses AES256 encryption.
    /// This header is valid only when the x-oss-server-side-encryption
    /// header is set to KMS.
    pub server_side_data_encryption: Option<String>,
    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    /// This header is valid only when the x-oss-server-side-encryption
    /// header is set to KMS.
    pub server_side_encryption_key_id: Option<String>,
    /// The tags that are specified for the object using a key-value pair.
    /// You can specify multiple tags for an object. Example: TagA=A&TagB=B.
    pub tagging: Option<String>,
    /// The access control list (ACL) of the object.
    pub object_acl: Option<String>,
    /// The storage class of the object.
    pub storage_class: Option<String>,
    /// The encoding type of the object name in the response. Valid value: url.
    /// The SDK requests url encoding, so the returned key arrives decoded.
    pub encoding_type: Option<String>,
    /// User-defined metadata, serialized as `x-oss-meta-*` request headers.
    pub metadata: HashMap<String, String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl InitiateMultipartUploadRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl InitiateMultipartUploadRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_cache_control(mut self, cache_control: impl Into<String>) -> Self {
        self.cache_control = Some(cache_control.into());
        self
    }

    #[inline]
    pub fn with_content_disposition(mut self, content_disposition: impl Into<String>) -> Self {
        self.content_disposition = Some(content_disposition.into());
        self
    }

    #[inline]
    pub fn with_content_encoding(mut self, content_encoding: impl Into<String>) -> Self {
        self.content_encoding = Some(content_encoding.into());
        self
    }

    #[inline]
    pub fn with_expires(mut self, expires: impl Into<String>) -> Self {
        self.expires = Some(expires.into());
        self
    }

    #[inline]
    pub fn with_forbid_overwrite(mut self, forbid_overwrite: impl Into<String>) -> Self {
        self.forbid_overwrite = Some(forbid_overwrite.into());
        self
    }

    #[inline]
    pub fn with_server_side_encryption(
        mut self,
        server_side_encryption: impl Into<String>,
    ) -> Self {
        self.server_side_encryption = Some(server_side_encryption.into());
        self
    }

    #[inline]
    pub fn with_server_side_data_encryption(
        mut self,
        server_side_data_encryption: impl Into<String>,
    ) -> Self {
        self.server_side_data_encryption = Some(server_side_data_encryption.into());
        self
    }

    #[inline]
    pub fn with_server_side_encryption_key_id(
        mut self,
        server_side_encryption_key_id: impl Into<String>,
    ) -> Self {
        self.server_side_encryption_key_id = Some(server_side_encryption_key_id.into());
        self
    }

    #[inline]
    pub fn with_tagging(mut self, tagging: impl Into<String>) -> Self {
        self.tagging = Some(tagging.into());
        self
    }

    #[inline]
    pub fn with_object_acl(mut self, object_acl: impl Into<String>) -> Self {
        self.object_acl = Some(object_acl.into());
        self
    }

    #[inline]
    pub fn with_storage_class(mut self, storage_class: impl Into<String>) -> Self {
        self.storage_class = Some(storage_class.into());
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }

    #[inline]
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }
}

/// The XML wire-format body of the InitiateMultipartUpload response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`InitiateMultipartUploadResult`].
#[derive(Debug, Default, Deserialize)]
pub struct InitiateMultipartUploadResultXml {
    /// The name of the bucket.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The name of the object.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The upload ID of the multipart upload task.
    #[serde(rename = "UploadId")]
    pub upload_id: Option<String>,

    /// The encoding type of the returned result.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,
}

/// The result for the InitiateMultipartUpload operation.
///
/// The getters collapse a missing value to `""`.
#[derive(Debug, Default)]
pub struct InitiateMultipartUploadResult {
    /// The name of the bucket.
    pub(crate) bucket: Option<String>,

    /// The name of the object.
    pub(crate) key: Option<String>,

    /// The upload ID of the multipart upload task.
    pub(crate) upload_id: Option<String>,

    /// The encoding type of the returned result.
    pub(crate) encoding_type: Option<String>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl InitiateMultipartUploadResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The bucket name of the multipart upload, or `""` when the server did not
    /// return one.
    #[inline]
    pub fn bucket(&self) -> &str {
        self.bucket.as_deref().unwrap_or("")
    }

    /// The key of the object for multipart upload, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn key(&self) -> &str {
        self.key.as_deref().unwrap_or("")
    }

    /// The unique ID of the multipart upload event, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn upload_id(&self) -> &str {
        self.upload_id.as_deref().unwrap_or("")
    }

    /// The encoding type of the returned result, or `""` when the server did not
    /// return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }
}

// ===== upload_part =====

/// Request for [`Client::upload_part`](crate::client::Client::upload_part).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::UploadPartRequest;
///
/// let request = UploadPartRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct UploadPartRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The data to upload as a part.
    pub body: Option<Arc<dyn ByteContent>>,
    /// Reports the byte-level progress of the upload. Not sent to the service.
    pub progress: Option<ProgressCallback>,
    /// The part number of the part to upload.
    /// Each part has an identifier number (partNumber).
    /// Range: 1~10000
    /// The size limit of a single part is between 100 KB and 5 GB.
    pub part_number: Option<i32>,
    /// The upload ID of the multipart upload.
    /// uploadId is used to uniquely identify which Object the uploaded Part belongs to.
    pub upload_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl UploadPartRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl UploadPartRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_body(mut self, body: Arc<dyn ByteContent>) -> Self {
        self.body = Some(body);
        self
    }

    #[inline]
    pub fn with_progress(mut self, progress: ProgressCallback) -> Self {
        self.progress = Some(progress);
        self
    }

    #[inline]
    pub fn with_part_number(mut self, part_number: i32) -> Self {
        self.part_number = Some(part_number);
        self
    }

    #[inline]
    pub fn with_upload_id(mut self, upload_id: impl Into<String>) -> Self {
        self.upload_id = Some(upload_id.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct UploadPartResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl UploadPartResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The MD5 hash of the part that was uploaded.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.headers.get("ETag").unwrap_or("")
    }

    /// The MD5 hash of the part content.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_md5(&self) -> &str {
        self.headers.get("Content-MD5").unwrap_or("")
    }

    /// The 64-bit CRC value of the part.
    /// This value is calculated based on the ECMA-182 standard.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn hash_crc64(&self) -> &str {
        self.headers.get("x-oss-hash-crc64ecma").unwrap_or("")
    }
}

// ===== upload_part_copy =====

/// Request for [`Client::upload_part_copy`](crate::client::Client::upload_part_copy).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::UploadPartCopyRequest;
///
/// let request = UploadPartCopyRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct UploadPartCopyRequest {
    /// The name of the destination bucket.
    pub bucket: Option<String>,
    /// The name of the destination object.
    pub key: Option<String>,
    /// The range of bytes to copy from the source object.
    /// Format: bytes=first-last
    pub copy_source_range: Option<String>,
    /// Copy condition: only copy if the source object's ETag matches this value.
    pub copy_source_if_match: Option<String>,
    /// Copy condition: only copy if the source object's ETag does not match this value.
    pub copy_source_if_none_match: Option<String>,
    /// Copy condition: only copy if the source object has not been modified since this time.
    /// The time must be in GMT. Example: Fri, 13 Nov 2015 14:47:53 GMT.
    pub copy_source_if_unmodified_since: Option<String>,
    /// Copy condition: only copy if the source object has been modified since this time.
    /// The time must be in GMT. Example: Fri, 13 Nov 2015 14:47:53 GMT.
    pub copy_source_if_modified_since: Option<String>,
    /// The name of the source bucket. Required when the source lives in another
    /// bucket; when it is empty, the destination `bucket` names the source bucket.
    pub source_bucket: Option<String>,
    /// The name of the source object. Required, and missing is rejected before the
    /// request is sent. The value is percent-encoded into the `x-oss-copy-source`
    /// header — every byte outside `[A-Za-z0-9-._~]`, '/' included — so a name
    /// carrying a header-hostile character still resolves to itself.
    pub source_key: Option<String>,
    /// The version ID of the source object. When set, appended to the
    /// `x-oss-copy-source` header as `?versionId=...`.
    pub source_version_id: Option<String>,
    /// The part number of the part to upload.
    /// Each part has an identifier number (partNumber).
    /// Range: 1~10000
    /// The size limit of a single part is between 100 KB and 5 GB.
    pub part_number: Option<i32>,
    /// The upload ID of the multipart upload.
    /// uploadId is used to uniquely identify which Object the uploaded Part belongs to.
    pub upload_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl UploadPartCopyRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl UploadPartCopyRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_copy_source_range(mut self, copy_source_range: impl Into<String>) -> Self {
        self.copy_source_range = Some(copy_source_range.into());
        self
    }

    #[inline]
    pub fn with_copy_source_if_match(mut self, copy_source_if_match: impl Into<String>) -> Self {
        self.copy_source_if_match = Some(copy_source_if_match.into());
        self
    }

    #[inline]
    pub fn with_copy_source_if_none_match(
        mut self,
        copy_source_if_none_match: impl Into<String>,
    ) -> Self {
        self.copy_source_if_none_match = Some(copy_source_if_none_match.into());
        self
    }

    #[inline]
    pub fn with_copy_source_if_unmodified_since(
        mut self,
        copy_source_if_unmodified_since: impl Into<String>,
    ) -> Self {
        self.copy_source_if_unmodified_since = Some(copy_source_if_unmodified_since.into());
        self
    }

    #[inline]
    pub fn with_copy_source_if_modified_since(
        mut self,
        copy_source_if_modified_since: impl Into<String>,
    ) -> Self {
        self.copy_source_if_modified_since = Some(copy_source_if_modified_since.into());
        self
    }

    #[inline]
    pub fn with_source_bucket(mut self, source_bucket: impl Into<String>) -> Self {
        self.source_bucket = Some(source_bucket.into());
        self
    }

    #[inline]
    pub fn with_source_key(mut self, source_key: impl Into<String>) -> Self {
        self.source_key = Some(source_key.into());
        self
    }

    #[inline]
    pub fn with_source_version_id(mut self, source_version_id: impl Into<String>) -> Self {
        self.source_version_id = Some(source_version_id.into());
        self
    }

    #[inline]
    pub fn with_part_number(mut self, part_number: i32) -> Self {
        self.part_number = Some(part_number);
        self
    }

    #[inline]
    pub fn with_upload_id(mut self, upload_id: impl Into<String>) -> Self {
        self.upload_id = Some(upload_id.into());
        self
    }
}

/// The XML wire-format body of the UploadPartCopy response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`UploadPartCopyResult`].
#[derive(Debug, Default, Deserialize)]
pub struct UploadPartCopyResultXml {
    /// The time when the part was last modified, read from the RFC3339
    /// `<LastModified>` element.
    #[serde(rename = "LastModified", with = "option_time_rfc3339_serde", default)]
    pub last_modified: Option<DateTime<Utc>>,

    /// The ETag of the uploaded part.
    #[serde(rename = "ETag")]
    pub etag: Option<String>,
}

/// The result for the UploadPartCopy operation.
///
/// Values are evaluated lazily: `last_modified`/`etag` read the parsed XML
/// body, `copy_source_version_id` reads the response headers. Every getter
/// returns a default when the value is absent.
#[derive(Debug, Default)]
pub struct UploadPartCopyResult {
    /// The parsed `<CopyPartResult>` XML body, or `None` when the response
    /// carries no body.
    pub(crate) xml_body: Option<UploadPartCopyResultXml>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl UploadPartCopyResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The time when the part was last modified.
    ///
    /// Returns `None` when the `<LastModified>` element is absent or is not a
    /// readable time.
    #[inline]
    pub fn last_modified_time(&self) -> Option<DateTime<Utc>> {
        self.xml_body.as_ref().and_then(|x| x.last_modified)
    }

    /// The ETag of the uploaded part.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.etag.as_deref())
            .unwrap_or("")
    }

    /// The version ID of the source object that was copied.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn copy_source_version_id(&self) -> &str {
        self.headers
            .get("x-oss-copy-source-version-id")
            .unwrap_or("")
    }
}

// ===== list_parts =====

/// Request for [`Client::list_parts`](crate::client::Client::list_parts).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ListPartsRequest;
///
/// let request = ListPartsRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct ListPartsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The maximum number of parts to return.
    /// Maximum value is 1000, default is 1000.
    pub max_parts: Option<i32>,
    /// The part number marker for specifying the starting position of the list.
    /// Only parts with part numbers greater than this value will be listed.
    pub part_number_marker: Option<i32>,
    /// The encoding type for the returned content.
    pub encoding_type: Option<String>,
    /// The upload ID of the multipart upload.
    pub upload_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListPartsRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl ListPartsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_max_parts(mut self, max_parts: i32) -> Self {
        self.max_parts = Some(max_parts);
        self
    }

    #[inline]
    pub fn with_part_number_marker(mut self, part_number_marker: i32) -> Self {
        self.part_number_marker = Some(part_number_marker);
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }

    #[inline]
    pub fn with_upload_id(mut self, upload_id: impl Into<String>) -> Self {
        self.upload_id = Some(upload_id.into());
        self
    }
}

/// The XML wire-format body of the ListParts response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`ListPartsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct ListPartsResultXml {
    /// The name of the bucket.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The encoding type of the returned content.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The name of the object.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The upload ID of the multipart upload task.
    #[serde(rename = "UploadId")]
    pub upload_id: Option<String>,

    /// The position from which the list starts.
    #[serde(rename = "PartNumberMarker")]
    pub part_number_marker: Option<i32>,

    /// The position from which the next list starts.
    #[serde(rename = "NextPartNumberMarker")]
    pub next_part_number_marker: Option<i32>,

    /// The maximum number of parts that can be returned.
    #[serde(rename = "MaxParts")]
    pub max_parts: Option<i32>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The container that stores information about the uploaded parts.
    #[serde(rename = "Part", default)]
    pub parts: Vec<Part>,
}

/// The result for the ListParts operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListPartsResult {
    /// The name of the bucket.
    pub(crate) bucket: Option<String>,

    /// The encoding type of the returned content.
    pub(crate) encoding_type: Option<String>,

    /// The name of the object.
    pub(crate) key: Option<String>,

    /// The upload ID of the multipart upload task.
    pub(crate) upload_id: Option<String>,

    /// The position from which the list starts.
    pub(crate) part_number_marker: Option<i32>,

    /// The position from which the next list starts.
    pub(crate) next_part_number_marker: Option<i32>,

    /// The maximum number of parts that can be returned.
    pub(crate) max_parts: Option<i32>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    /// The container that stores information about the uploaded parts.
    pub(crate) parts: Vec<Part>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListPartsResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The bucket name, or `""` when the server did not return one.
    #[inline]
    pub fn bucket(&self) -> &str {
        self.bucket.as_deref().unwrap_or("")
    }

    /// The encoding type of the returned content, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }

    /// The object key, or `""` when the server did not return one.
    #[inline]
    pub fn key(&self) -> &str {
        self.key.as_deref().unwrap_or("")
    }

    /// The upload ID, or `""` when the server did not return one.
    #[inline]
    pub fn upload_id(&self) -> &str {
        self.upload_id.as_deref().unwrap_or("")
    }

    /// The part number marker for the list, or `-1` when the server did not
    /// return one.
    #[inline]
    pub fn part_number_marker(&self) -> i32 {
        self.part_number_marker.unwrap_or(-1)
    }

    /// The next part number marker if the results are truncated, or `-1` when
    /// the server did not return one.
    #[inline]
    pub fn next_part_number_marker(&self) -> i32 {
        self.next_part_number_marker.unwrap_or(-1)
    }

    /// The maximum number of parts returned, or `-1` when the server did not
    /// return one.
    #[inline]
    pub fn max_parts(&self) -> i32 {
        self.max_parts.unwrap_or(-1)
    }

    /// Whether the results are truncated, or `false` when the server did not
    /// return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The list of parts.
    #[inline]
    pub fn parts(&self) -> &Vec<Part> {
        &self.parts
    }
}

/// A multipart part. Used both as the `<Part>` element of the
/// [`CompleteMultipartUpload`] request body (only `part_number` and `etag` are
/// serialized) and as the parsed part entry of a ListParts response.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Part {
    /// The part number.
    #[serde(rename = "PartNumber", skip_serializing_if = "Option::is_none")]
    pub part_number: Option<i32>,

    /// The time when the part was uploaded.
    #[serde(
        rename = "LastModified",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing
    )]
    pub last_modified: Option<DateTime<Utc>>,

    // quick-xml already escapes text content; pre-escaping here would
    // double-escape quotes and the service would reject the part.
    /// The ETag value returned by OSS after the part is uploaded.
    #[serde(rename = "ETag", skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,

    /// The size of the part. Unit: bytes.
    #[serde(rename = "Size", default, skip_serializing)]
    pub size: Option<i64>,

    /// The part's CRC64-ECMA value from ListParts, if returned by OSS.
    #[serde(rename = "HashCrc64ecma", skip_serializing)]
    pub hash_crc64: Option<String>,
}

// ===== complete_multipart_upload =====

/// The `<CompleteMultipartUpload>` request body, nesting the part list.
#[derive(Debug, Default, Serialize)]
pub struct CompleteMultipartUpload {
    /// The container that stores information about uploaded parts.
    #[serde(rename = "Part")]
    pub parts: Vec<Part>,
}

/// Request for [`Client::complete_multipart_upload`](crate::client::Client::complete_multipart_upload).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::CompleteMultipartUploadRequest;
///
/// let request = CompleteMultipartUploadRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct CompleteMultipartUploadRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The container that stores information about uploaded parts, carried in
    /// the `<CompleteMultipartUpload>` XML request body.
    pub complete_multipart_upload: Option<CompleteMultipartUpload>,
    /// Specify whether to overwrite the target object if it already exists.
    /// Valid values: true and false
    pub forbid_overwrite: Option<String>,
    /// Specify whether to list all uploaded parts for the current UploadId.
    /// Valid value: yes
    pub complete_all: Option<String>,
    /// The access control list (ACL) of the object.
    pub object_acl: Option<String>,
    /// A callback parameter is a Base64-encoded string that contains multiple
    /// fields in the JSON format.
    pub callback: Option<String>,
    /// Configure custom parameters by using the callback-var parameter.
    pub callback_var: Option<String>,
    /// The encoding type of the object names in the response. Valid value: url.
    /// The SDK requests url encoding, so the returned key arrives decoded.
    pub encoding_type: Option<String>,
    /// The upload ID of the multipart upload.
    pub upload_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl CompleteMultipartUploadRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl CompleteMultipartUploadRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_complete_multipart_upload(
        mut self,
        complete_multipart_upload: CompleteMultipartUpload,
    ) -> Self {
        self.complete_multipart_upload = Some(complete_multipart_upload);
        self
    }

    #[inline]
    pub fn with_forbid_overwrite(mut self, forbid_overwrite: impl Into<String>) -> Self {
        self.forbid_overwrite = Some(forbid_overwrite.into());
        self
    }

    #[inline]
    pub fn with_complete_all(mut self, complete_all: impl Into<String>) -> Self {
        self.complete_all = Some(complete_all.into());
        self
    }

    #[inline]
    pub fn with_object_acl(mut self, object_acl: impl Into<String>) -> Self {
        self.object_acl = Some(object_acl.into());
        self
    }

    #[inline]
    pub fn with_callback(mut self, callback: impl Into<String>) -> Self {
        self.callback = Some(callback.into());
        self
    }

    #[inline]
    pub fn with_callback_var(mut self, callback_var: impl Into<String>) -> Self {
        self.callback_var = Some(callback_var.into());
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }

    #[inline]
    pub fn with_upload_id(mut self, upload_id: impl Into<String>) -> Self {
        self.upload_id = Some(upload_id.into());
        self
    }
}

/// The XML wire-format body of the CompleteMultipartUpload response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`CompleteMultipartUploadResult`].
#[derive(Debug, Default, Deserialize)]
pub struct CompleteMultipartUploadResultXml {
    /// The encoding type of the returned result.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The URL of the created object.
    #[serde(rename = "Location")]
    pub location: Option<String>,

    /// The name of the bucket.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The name of the created object.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The ETag of the created object.
    #[serde(rename = "ETag")]
    pub etag: Option<String>,
}

#[derive(Debug, Default)]
/// The result for the CompleteMultipartUpload operation.
///
/// Values are evaluated lazily: the body getters read the parsed XML body,
/// `version_id` reads the response headers. Every getter but `callback_result`
/// returns a default when the value is absent.
pub struct CompleteMultipartUploadResult {
    /// The parsed `<CompleteMultipartUploadResult>` XML body, or `None` when the
    /// request carried a callback and the body is the callback JSON instead.
    pub(crate) xml_body: Option<CompleteMultipartUploadResultXml>,

    pub(crate) callback_result: Option<String>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl CompleteMultipartUploadResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The encoding type of the returned result.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.encoding_type.as_deref())
            .unwrap_or("")
    }

    /// The URL of the created object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn location(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.location.as_deref())
            .unwrap_or("")
    }

    /// The name of the bucket.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn bucket(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.bucket.as_deref())
            .unwrap_or("")
    }

    /// The name of the created object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn key(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.key.as_deref())
            .unwrap_or("")
    }

    /// The ETag of the created object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.etag.as_deref())
            .unwrap_or("")
    }

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }

    /// The body the callback server returned, or `None` when the request set no
    /// callback or the callback produced no body.
    #[inline]
    pub fn callback_result(&self) -> Option<&str> {
        self.callback_result.as_deref()
    }
}

// ===== abort_multipart_upload =====

/// Request for [`Client::abort_multipart_upload`](crate::client::Client::abort_multipart_upload).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::AbortMultipartUploadRequest;
///
/// let request = AbortMultipartUploadRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct AbortMultipartUploadRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The upload ID of the multipart upload to abort.
    pub upload_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl AbortMultipartUploadRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl AbortMultipartUploadRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_upload_id(mut self, upload_id: impl Into<String>) -> Self {
        self.upload_id = Some(upload_id.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct AbortMultipartUploadResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl AbortMultipartUploadResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }
}

// ===== list_multipart_uploads =====

/// Request for [`Client::list_multipart_uploads`](crate::client::Client::list_multipart_uploads).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ListMultipartUploadsRequest;
///
/// let request = ListMultipartUploadsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct ListMultipartUploadsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The delimiter for grouping object names.
    pub delimiter: Option<String>,
    /// The maximum number of multipart uploads to return.
    /// Maximum value is 1000, default is 1000.
    pub max_uploads: Option<i32>,
    /// The key marker for specifying the starting position of the result.
    pub key_marker: Option<String>,
    /// The prefix to limit the returned object keys.
    pub prefix: Option<String>,
    /// The upload ID marker for specifying the starting position of the result.
    pub upload_id_marker: Option<String>,
    /// The encoding type for the returned content.
    pub encoding_type: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListMultipartUploadsRequest {
    /// Returns the custom HTTP headers sent with the request.
    #[inline]
    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.common.headers
    }

    /// Returns the custom URL query parameters sent with the request.
    #[inline]
    pub fn get_parameters(&self) -> &HashMap<String, String> {
        &self.common.parameters
    }

    /// Adds or overwrites a custom HTTP header. Keys are stored verbatim here;
    /// header names are normalized (case-insensitive) when merged into the input.
    #[inline]
    pub fn set_header(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.common.headers.insert(name.into(), value.into());
        self
    }

    /// Adds or overwrites a custom URL query parameter. Query parameter keys
    /// are case-sensitive: the key is stored exactly as given.
    #[inline]
    pub fn set_parameter(
        &mut self,
        name: impl Into<String>,
        value: impl Into<String>,
    ) -> &mut Self {
        self.common.parameters.insert(name.into(), value.into());
        self
    }
}

impl ListMultipartUploadsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.delimiter = Some(delimiter.into());
        self
    }

    #[inline]
    pub fn with_max_uploads(mut self, max_uploads: i32) -> Self {
        self.max_uploads = Some(max_uploads);
        self
    }

    #[inline]
    pub fn with_key_marker(mut self, key_marker: impl Into<String>) -> Self {
        self.key_marker = Some(key_marker.into());
        self
    }

    #[inline]
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    #[inline]
    pub fn with_upload_id_marker(mut self, upload_id_marker: impl Into<String>) -> Self {
        self.upload_id_marker = Some(upload_id_marker.into());
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }
}

/// The XML wire-format body of the ListMultipartUploads response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`ListMultipartUploadsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct ListMultipartUploadsResultXml {
    /// The name of the bucket.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The encoding type of the returned content.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The name of the object after which the list starts.
    #[serde(rename = "KeyMarker")]
    pub key_marker: Option<String>,

    /// The upload ID after which the list starts.
    #[serde(rename = "UploadIdMarker")]
    pub upload_id_marker: Option<String>,

    /// The name of the object after which the next list starts.
    #[serde(rename = "NextKeyMarker")]
    pub next_key_marker: Option<String>,

    /// The upload ID after which the next list starts.
    #[serde(rename = "NextUploadIdMarker")]
    pub next_upload_id_marker: Option<String>,

    /// The maximum number of multipart upload tasks that can be returned.
    #[serde(rename = "MaxUploads")]
    pub max_uploads: Option<i32>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The character used to group objects by name.
    #[serde(rename = "Delimiter")]
    pub delimiter: Option<String>,

    /// The prefix that the names of the returned objects must contain.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// The container that stores information about the ongoing uploads.
    #[serde(rename = "Upload", default)]
    pub uploads: Vec<MultipartUpload>,
}

/// The result for the ListMultipartUploads operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListMultipartUploadsResult {
    /// The name of the bucket.
    pub(crate) bucket: Option<String>,

    /// The encoding type of the returned content.
    pub(crate) encoding_type: Option<String>,

    /// The name of the object after which the list starts.
    pub(crate) key_marker: Option<String>,

    /// The upload ID after which the list starts.
    pub(crate) upload_id_marker: Option<String>,

    /// The name of the object after which the next list starts.
    pub(crate) next_key_marker: Option<String>,

    /// The upload ID after which the next list starts.
    pub(crate) next_upload_id_marker: Option<String>,

    /// The maximum number of multipart upload tasks that can be returned.
    pub(crate) max_uploads: Option<i32>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    /// The character used to group objects by name.
    pub(crate) delimiter: Option<String>,

    /// The prefix that the names of the returned objects must contain.
    pub(crate) prefix: Option<String>,

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    pub(crate) common_prefixes: Vec<CommonPrefix>,

    /// The container that stores information about the ongoing uploads.
    pub(crate) uploads: Vec<MultipartUpload>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListMultipartUploadsResult {
    /// The HTTP status code of the response (e.g. 200, 204), or `0` when
    /// not set.
    #[inline]
    pub fn status(&self) -> i32 {
        self.status
    }

    /// The HTTP headers of the response.
    #[inline]
    pub fn headers(&self) -> &Headers {
        &self.headers
    }

    /// The bucket name, or `""` when the server did not return one.
    #[inline]
    pub fn bucket(&self) -> &str {
        self.bucket.as_deref().unwrap_or("")
    }

    /// The encoding type of the returned content, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }

    /// The starting object key position of the list, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn key_marker(&self) -> &str {
        self.key_marker.as_deref().unwrap_or("")
    }

    /// The starting upload ID position of the list, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn upload_id_marker(&self) -> &str {
        self.upload_id_marker.as_deref().unwrap_or("")
    }

    /// The next key marker if the results are truncated, or `""` when the server
    /// did not return one.
    #[inline]
    pub fn next_key_marker(&self) -> &str {
        self.next_key_marker.as_deref().unwrap_or("")
    }

    /// The next upload ID marker if the results are truncated, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn next_upload_id_marker(&self) -> &str {
        self.next_upload_id_marker.as_deref().unwrap_or("")
    }

    /// The maximum number of uploads returned, or `-1` when the server did not
    /// return one.
    #[inline]
    pub fn max_uploads(&self) -> i32 {
        self.max_uploads.unwrap_or(-1)
    }

    /// Whether the results are truncated, or `false` when the server did not
    /// return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The delimiter used for grouping object names, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn delimiter(&self) -> &str {
        self.delimiter.as_deref().unwrap_or("")
    }

    /// The prefix used to limit object keys, or `""` when the server did not
    /// return one.
    #[inline]
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or("")
    }

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    #[inline]
    pub fn common_prefixes(&self) -> &Vec<CommonPrefix> {
        &self.common_prefixes
    }

    /// The list of multipart uploads.
    #[inline]
    pub fn uploads(&self) -> &Vec<MultipartUpload> {
        &self.uploads
    }
}

/// The container that stores information about an ongoing multipart upload,
/// serialized as the `<Upload>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct MultipartUpload {
    /// The name of the object.
    #[serde(rename = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// The upload ID of the multipart upload task.
    #[serde(rename = "UploadId", skip_serializing_if = "Option::is_none")]
    pub upload_id: Option<String>,

    /// The time when the multipart upload task was initiated.
    #[serde(rename = "Initiated", skip_serializing_if = "Option::is_none")]
    pub initiated: Option<String>,
}
