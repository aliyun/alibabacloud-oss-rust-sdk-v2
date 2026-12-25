//! Object basic operations: put/get/head/delete/copy/meta and batch delete.

use super::RequestCommon;
use crate::models::Owner;
use crate::utils::option_time_rfc3339_serde;
use crate::{BodyStream, ByteContent, Headers, ProgressCallback};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

// ===== Shared object shapes =====

/// The metadata of a returned object, serialized as the `<Contents>` XML
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ObjectProperties {
    /// The name of the object.
    #[serde(rename = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// The type of the object. Valid values: Normal, Multipart and Appendable.
    #[serde(rename = "Type", skip_serializing_if = "Option::is_none")]
    pub obj_type: Option<String>,

    /// The size of the returned object. Unit: bytes.
    #[serde(rename = "Size", skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,

    /// The entity tag (ETag).
    #[serde(rename = "ETag", skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,

    /// The time when the returned objects were last modified.
    #[serde(
        rename = "LastModified",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified: Option<DateTime<Utc>>,

    /// The storage class of the object.
    #[serde(rename = "StorageClass", skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner", skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,

    /// The restoration status of the object.
    #[serde(rename = "RestoreInfo", skip_serializing_if = "Option::is_none")]
    pub restore_info: Option<String>,

    /// The time when the storage class of the object is converted to Cold
    /// Archive or Deep Cold Archive based on lifecycle rules.
    #[serde(
        rename = "TransitionTime",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub transition_time: Option<DateTime<Utc>>,
}

// ===== put_object =====

/// Request for [`Client::put_object`](crate::client::Client::put_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutObjectRequest;
///
/// let request = PutObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Clone, Default)]
pub struct PutObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// Object data.
    pub body: Option<Arc<dyn ByteContent>>,
    /// Reports the byte-level progress of the upload. Not sent to the service.
    pub progress: Option<ProgressCallback>,
    /// The caching behavior of the web page when the object is downloaded.
    pub cache_control: Option<String>,
    /// The method that is used to access the object.
    pub content_disposition: Option<String>,
    /// The method that is used to encode the object.
    pub content_encoding: Option<String>,
    /// The size of the data in the HTTP message body. Unit: bytes.
    pub content_length: Option<u64>,
    /// The MD5 hash of the object that you want to upload.
    pub content_md5: Option<String>,
    /// A standard MIME type describing the format of the contents.
    pub content_type: Option<String>,
    /// The expiration time of the cache in UTC.
    pub expires: Option<String>,
    /// Specifies whether the object that is uploaded by calling the PutObject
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
    /// A callback parameter is a Base64-encoded string that contains multiple
    /// fields in the JSON format.
    pub callback: Option<String>,
    /// Configure custom parameters by using the callback-var parameter.
    pub callback_var: Option<String>,
    /// Specify the speed limit value. The speed limit value ranges from 245760
    /// to 838860800, with a unit of bit/s.
    pub traffic_limit: Option<u64>,
    /// The access control list (ACL) of the object.
    pub object_acl: Option<String>,
    /// The storage class of the object.
    pub storage_class: Option<String>,
    /// User-defined metadata, serialized as `x-oss-meta-*` request headers.
    pub metadata: HashMap<String, String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutObjectRequest {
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

impl PutObjectRequest {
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
    pub fn with_content_length(mut self, content_length: u64) -> Self {
        self.content_length = Some(content_length);
        self
    }

    #[inline]
    pub fn with_content_md5(mut self, content_md5: impl Into<String>) -> Self {
        self.content_md5 = Some(content_md5.into());
        self
    }

    #[inline]
    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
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
    pub fn with_traffic_limit(mut self, traffic_limit: u64) -> Self {
        self.traffic_limit = Some(traffic_limit);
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
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }
}

#[derive(Default)]
pub struct PutObjectResult {
    pub(crate) callback_result: Option<String>,
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutObjectResult {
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

    /// Content-Md5 for the uploaded object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_md5(&self) -> &str {
        self.headers.get("Content-MD5").unwrap_or("")
    }

    /// Entity tag for the uploaded object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.headers.get("ETag").unwrap_or("")
    }

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn hash_crc64(&self) -> &str {
        self.headers.get("x-oss-hash-crc64ecma").unwrap_or("")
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

// ===== get_object =====

/// Request for [`Client::get_object`](crate::client::Client::get_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetObjectRequest;
///
/// let request = GetObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Clone, Default)]
pub struct GetObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// If the ETag specified in the request matches the ETag value of the
    /// object, the object and 200 OK are returned. Otherwise, 412
    /// Precondition Failed is returned.
    pub if_match: Option<String>,
    /// If the ETag specified in the request does not match the ETag value of
    /// the object, the object and 200 OK are returned. Otherwise, 304 Not
    /// Modified is returned.
    pub if_none_match: Option<String>,
    /// If the time specified in this header is earlier than the object modified
    /// time or is invalid, the object and 200 OK are returned. Otherwise,
    /// 304 Not Modified is returned. The time must be in GMT. Example: Fri,
    /// 13 Nov 2015 14:47:53 GMT.
    pub if_modified_since: Option<String>,
    /// If the time specified in this header is the same as or later than the
    /// object modified time, the object and 200 OK are returned. Otherwise,
    /// 412 Precondition Failed is returned. The time must be in GMT.
    /// Example: Fri, 13 Nov 2015 14:47:53 GMT.
    pub if_unmodified_since: Option<String>,
    /// The content range of the object to be returned.
    /// If the value of Range is valid, the total size of the object and the
    /// content range are returned. For example, `Range: bytes=0-9`
    /// indicates that the range of data returned is the first 10 bytes.
    /// However, if the value of Range is invalid, the entire object is
    /// returned, and the response does not include the Content-Range
    /// parameter.
    pub range: Option<String>,
    /// Specify standard behaviors to download data by range
    /// If the value is "standard", the download behavior is modified when the
    /// specified range is not within the valid range. For an object whose
    /// size is 1,000 bytes:
    /// 1) If you set Range: bytes to 500-2000, the value at the end of the
    ///    range is invalid.
    ///    In this case, OSS returns HTTP status code 206 and the data that is
    ///    within the range of byte 500 to byte 999.
    /// 2) If you set Range: bytes to 1000-2000, the value at the start of the
    ///    range is invalid.
    ///    In this case, OSS returns HTTP status code 416 and the InvalidRange
    ///    error code.
    pub range_behavior: Option<String>,
    /// Specify the speed limit value. The speed limit value ranges from 245760
    /// to 838860800, with a unit of bit/s.
    pub traffic_limit: Option<u64>,
    /// The cache-control header to be returned in the response.
    pub response_cache_control: Option<String>,
    /// The content-disposition header to be returned in the response.
    pub response_content_disposition: Option<String>,
    /// The content-encoding header to be returned in the response.
    pub response_content_encoding: Option<String>,
    /// The content-language header to be returned in the response.
    pub response_content_language: Option<String>,
    /// The content-type header to be returned in the response.
    pub response_content_type: Option<String>,
    /// The expires header to be returned in the response.
    pub response_expires: Option<String>,
    /// VersionId used to reference a specific version of the object.
    pub version_id: Option<String>,
    /// Image processing parameters
    pub process: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetObjectRequest {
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

impl GetObjectRequest {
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
    pub fn with_if_match(mut self, if_match: impl Into<String>) -> Self {
        self.if_match = Some(if_match.into());
        self
    }

    #[inline]
    pub fn with_if_none_match(mut self, if_none_match: impl Into<String>) -> Self {
        self.if_none_match = Some(if_none_match.into());
        self
    }

    #[inline]
    pub fn with_if_modified_since(mut self, if_modified_since: impl Into<String>) -> Self {
        self.if_modified_since = Some(if_modified_since.into());
        self
    }

    #[inline]
    pub fn with_if_unmodified_since(mut self, if_unmodified_since: impl Into<String>) -> Self {
        self.if_unmodified_since = Some(if_unmodified_since.into());
        self
    }

    #[inline]
    pub fn with_range(mut self, range: impl Into<String>) -> Self {
        self.range = Some(range.into());
        self
    }

    #[inline]
    pub fn with_range_behavior(mut self, range_behavior: impl Into<String>) -> Self {
        self.range_behavior = Some(range_behavior.into());
        self
    }

    #[inline]
    pub fn with_traffic_limit(mut self, traffic_limit: u64) -> Self {
        self.traffic_limit = Some(traffic_limit);
        self
    }

    #[inline]
    pub fn with_response_cache_control(
        mut self,
        response_cache_control: impl Into<String>,
    ) -> Self {
        self.response_cache_control = Some(response_cache_control.into());
        self
    }

    #[inline]
    pub fn with_response_content_disposition(
        mut self,
        response_content_disposition: impl Into<String>,
    ) -> Self {
        self.response_content_disposition = Some(response_content_disposition.into());
        self
    }

    #[inline]
    pub fn with_response_content_encoding(
        mut self,
        response_content_encoding: impl Into<String>,
    ) -> Self {
        self.response_content_encoding = Some(response_content_encoding.into());
        self
    }

    #[inline]
    pub fn with_response_content_language(
        mut self,
        response_content_language: impl Into<String>,
    ) -> Self {
        self.response_content_language = Some(response_content_language.into());
        self
    }

    #[inline]
    pub fn with_response_content_type(mut self, response_content_type: impl Into<String>) -> Self {
        self.response_content_type = Some(response_content_type.into());
        self
    }

    #[inline]
    pub fn with_response_expires(mut self, response_expires: impl Into<String>) -> Self {
        self.response_expires = Some(response_expires.into());
        self
    }

    #[inline]
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }

    #[inline]
    pub fn with_process(mut self, process: impl Into<String>) -> Self {
        self.process = Some(process.into());
        self
    }
}

#[derive(Default)]
pub struct GetObjectResult {
    pub(crate) body: BodyStream,
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl GetObjectResult {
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

    /// Size of the body in bytes.
    ///
    /// Returns -1 when the server did not return this value.
    #[inline]
    pub fn content_length(&self) -> i64 {
        self.headers.as_i64_or("Content-Length", -1)
    }

    /// The portion of the object returned in the response.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_range(&self) -> &str {
        self.headers.get("Content-Range").unwrap_or("")
    }

    /// A standard MIME type describing the format of the object data.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_type(&self) -> &str {
        self.headers.get("Content-Type").unwrap_or("")
    }

    /// The entity tag (ETag). An ETag is created when an object is created to
    /// identify the content of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.headers.get("ETag").unwrap_or("")
    }

    /// The time when the returned objects were last modified.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn last_modified(&self) -> &str {
        self.headers.get("Last-Modified").unwrap_or("")
    }

    /// The time when the object was last modified, as a timestamp instead of
    /// the raw header text.
    ///
    /// Returns `None` when the header is absent or is not an HTTP-date.
    #[inline]
    pub fn last_modified_time(&self) -> Option<DateTime<Utc>> {
        self.headers.as_http_date("Last-Modified")
    }

    /// The storage class of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn storage_class(&self) -> &str {
        self.headers.get("x-oss-storage-class").unwrap_or("")
    }

    /// Content-Md5 for the uploaded object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_md5(&self) -> &str {
        self.headers.get("Content-MD5").unwrap_or("")
    }

    /// If the requested object is encrypted by using a server-side encryption
    /// algorithm based on entropy encoding, OSS automatically decrypts the
    /// object and returns the decrypted object after OSS receives the GetObject
    /// request. The x-oss-server-side-encryption header is included in the
    /// response to indicate the encryption algorithm used to encrypt the
    /// object on the server.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn server_side_encryption(&self) -> &str {
        self.headers
            .get("x-oss-server-side-encryption")
            .unwrap_or("")
    }

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn server_side_data_encryption(&self) -> &str {
        self.headers
            .get("x-oss-server-side-data-encryption")
            .unwrap_or("")
    }

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn sse_kms_key_id(&self) -> &str {
        self.headers
            .get("x-oss-server-side-encryption-key-id")
            .unwrap_or("")
    }

    /// The type of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn object_type(&self) -> &str {
        self.headers.get("x-oss-object-type").unwrap_or("")
    }

    /// The next append position, or `None` if the response header is missing, invalid, or negative.
    #[inline]
    pub fn next_append_position(&self) -> Option<i64> {
        let position = self
            .headers
            .get("x-oss-next-append-position")?
            .parse()
            .ok()?;
        (position >= 0).then_some(position)
    }

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn hash_crc64(&self) -> &str {
        self.headers.get("x-oss-hash-crc64ecma").unwrap_or("")
    }

    /// The lifecycle information about the object.
    /// If lifecycle rules are configured for the object, this header is
    /// included in the response. This header contains the following
    /// parameters: expiry-date that indicates the expiration time of the
    /// object, and rule-id that indicates the ID of the matched lifecycle
    /// rule.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn expiration(&self) -> &str {
        self.headers.get("x-oss-expiration").unwrap_or("")
    }

    /// The status of the object when you restore an object.
    /// If the storage class of the bucket is Archive and a RestoreObject
    /// request is submitted,
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn restore(&self) -> &str {
        self.headers.get("x-oss-restore").unwrap_or("")
    }

    /// The result of an event notification that is triggered for the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn process_status(&self) -> &str {
        self.headers.get("x-oss-process-status").unwrap_or("")
    }

    /// The number of tags added to the object.
    /// This header is included in the response only when you have read
    /// permissions on tags.
    ///
    /// Returns -1 when the server did not return this value.
    #[inline]
    pub fn tagging_count(&self) -> i32 {
        self.headers.as_i32_or("x-oss-tagging-count", -1)
    }

    /// Specifies whether the object retrieved was (true) or was not (false) a
    /// Delete Marker.
    ///
    /// Returns `false` when the server did not return this value.
    #[inline]
    pub fn delete_marker(&self) -> bool {
        self.headers.as_bool_or("x-oss-delete-marker", false)
    }

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }

    /// The body stream, kept by the result.
    ///
    /// A chunk is taken with [`futures_util::StreamExt::next`] or
    /// [`futures_util::TryStreamExt::try_next`] on the borrowed stream. A read
    /// that is cancelled leaves the stream here, and a later read continues from
    /// the chunk it was waiting for. The stream is always present: after
    /// [`take_body`](Self::take_body) it is an empty one, and a body with no
    /// content reads as no chunks.
    ///
    /// ```
    /// # use alibabacloud_oss_v2::models::GetObjectResult;
    /// # use futures_util::TryStreamExt;
    /// # type BoxedError = Box<dyn std::error::Error + Send + Sync>;
    /// # #[allow(dead_code)]
    /// async fn download(mut result: GetObjectResult) -> Result<(), BoxedError> {
    ///     let mut data = Vec::new();
    ///     while let Some(chunk) = result.body_mut().try_next().await? {
    ///         data.extend_from_slice(&chunk);
    ///     }
    ///     Ok(())
    /// }
    /// ```
    #[inline]
    pub fn body_mut(&mut self) -> &mut BodyStream {
        &mut self.body
    }

    /// Takes the body stream out of the result, for a read that ends here.
    ///
    /// An empty stream takes the place of the one handed out. Dropping the taken
    /// stream discards its unread remainder, and [`BodyStream::close`] does the
    /// same while leaving the stream with the result.
    #[inline]
    pub fn take_body(&mut self) -> BodyStream {
        std::mem::take(&mut self.body)
    }
}

impl std::fmt::Debug for GetObjectResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Header-backed values are already visible through `headers`.
        f.debug_struct("GetObjectResult")
            .field("body_stream", &"<stream>")
            .field("status", &self.status)
            .field("headers", &self.headers)
            .finish()
    }
}

// ===== head_object =====

/// Request for [`Client::head_object`](crate::client::Client::head_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::HeadObjectRequest;
///
/// let request = HeadObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct HeadObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// If the ETag specified in the request matches the ETag value of the
    /// object, the object and 200 OK are returned. Otherwise, 412
    /// Precondition Failed is returned.
    pub if_match: Option<String>,
    /// If the ETag specified in the request does not match the ETag value of
    /// the object, the object and 200 OK are returned. Otherwise, 304 Not
    /// Modified is returned.
    pub if_none_match: Option<String>,
    /// If the time specified in this header is earlier than the object modified
    /// time or is invalid, the object and 200 OK are returned. Otherwise,
    /// 304 Not Modified is returned. The time must be in GMT. Example: Fri,
    /// 13 Nov 2015 14:47:53 GMT.
    pub if_modified_since: Option<String>,
    /// If the time specified in this header is the same as or later than the
    /// object modified time, the object and 200 OK are returned. Otherwise,
    /// 412 Precondition Failed is returned. The time must be in GMT.
    /// Example: Fri, 13 Nov 2015 14:47:53 GMT.
    pub if_unmodified_since: Option<String>,
    /// VersionId used to reference a specific version of the object.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl HeadObjectRequest {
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

impl HeadObjectRequest {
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
    pub fn with_if_match(mut self, if_match: impl Into<String>) -> Self {
        self.if_match = Some(if_match.into());
        self
    }

    #[inline]
    pub fn with_if_none_match(mut self, if_none_match: impl Into<String>) -> Self {
        self.if_none_match = Some(if_none_match.into());
        self
    }

    #[inline]
    pub fn with_if_modified_since(mut self, if_modified_since: impl Into<String>) -> Self {
        self.if_modified_since = Some(if_modified_since.into());
        self
    }

    #[inline]
    pub fn with_if_unmodified_since(mut self, if_unmodified_since: impl Into<String>) -> Self {
        self.if_unmodified_since = Some(if_unmodified_since.into());
        self
    }

    #[inline]
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct HeadObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl HeadObjectResult {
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

    /// Size of the body in bytes.
    ///
    /// Returns -1 when the server did not return this value.
    #[inline]
    pub fn content_length(&self) -> i64 {
        self.headers.as_i64_or("Content-Length", -1)
    }

    /// A standard MIME type describing the format of the object data.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_type(&self) -> &str {
        self.headers.get("Content-Type").unwrap_or("")
    }

    /// The entity tag (ETag). An ETag is created when an object is created to
    /// identify the content of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.headers.get("ETag").unwrap_or("")
    }

    /// The time when the returned objects were last modified.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn last_modified(&self) -> &str {
        self.headers.get("Last-Modified").unwrap_or("")
    }

    /// The time when the object was last modified, as a timestamp instead of
    /// the raw header text.
    ///
    /// Returns `None` when the header is absent or is not an HTTP-date.
    #[inline]
    pub fn last_modified_time(&self) -> Option<DateTime<Utc>> {
        self.headers.as_http_date("Last-Modified")
    }

    /// The storage class of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn storage_class(&self) -> &str {
        self.headers.get("x-oss-storage-class").unwrap_or("")
    }

    /// Content-Md5 for the uploaded object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn content_md5(&self) -> &str {
        self.headers.get("Content-MD5").unwrap_or("")
    }

    /// If the requested object is encrypted by using a server-side encryption
    /// algorithm based on entropy encoding, OSS automatically decrypts the
    /// object and returns the decrypted object after OSS receives the GetObject
    /// request. The x-oss-server-side-encryption header is included in the
    /// response to indicate the encryption algorithm used to encrypt the
    /// object on the server.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn server_side_encryption(&self) -> &str {
        self.headers
            .get("x-oss-server-side-encryption")
            .unwrap_or("")
    }

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn server_side_data_encryption(&self) -> &str {
        self.headers
            .get("x-oss-server-side-data-encryption")
            .unwrap_or("")
    }

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn sse_kms_key_id(&self) -> &str {
        self.headers
            .get("x-oss-server-side-encryption-key-id")
            .unwrap_or("")
    }

    /// The type of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn object_type(&self) -> &str {
        self.headers.get("x-oss-object-type").unwrap_or("")
    }

    /// The next append position, or `None` if the response header is missing, invalid, or negative.
    #[inline]
    pub fn next_append_position(&self) -> Option<i64> {
        let position = self
            .headers
            .get("x-oss-next-append-position")?
            .parse()
            .ok()?;
        (position >= 0).then_some(position)
    }

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn hash_crc64(&self) -> &str {
        self.headers.get("x-oss-hash-crc64ecma").unwrap_or("")
    }

    /// The lifecycle information about the object.
    /// If lifecycle rules are configured for the object, this header is
    /// included in the response. This header contains the following
    /// parameters: expiry-date that indicates the expiration time of the
    /// object, and rule-id that indicates the ID of the matched lifecycle
    /// rule.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn expiration(&self) -> &str {
        self.headers.get("x-oss-expiration").unwrap_or("")
    }

    /// The status of the object when you restore an object.
    /// If the storage class of the bucket is Archive and a RestoreObject
    /// request is submitted,
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn restore(&self) -> &str {
        self.headers.get("x-oss-restore").unwrap_or("")
    }

    /// The result of an event notification that is triggered for the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn process_status(&self) -> &str {
        self.headers.get("x-oss-process-status").unwrap_or("")
    }

    /// The number of tags added to the object.
    /// This header is included in the response only when you have read
    /// permissions on tags.
    ///
    /// Returns -1 when the server did not return this value.
    #[inline]
    pub fn tagging_count(&self) -> i32 {
        self.headers.as_i32_or("x-oss-tagging-count", -1)
    }

    /// Specifies whether the object retrieved was (true) or was not (false) a
    /// Delete Marker.
    ///
    /// Returns `false` when the server did not return this value.
    #[inline]
    pub fn delete_marker(&self) -> bool {
        self.headers.as_bool_or("x-oss-delete-marker", false)
    }

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }

    /// The time when the object was sealed.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn sealed_time(&self) -> &str {
        self.headers.get("x-oss-sealed-time").unwrap_or("")
    }

    /// The time when the object was transitioned.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn transition_time(&self) -> &str {
        self.headers.get("x-oss-transition-time").unwrap_or("")
    }

    /// The last access time of the object.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn last_access_time(&self) -> &str {
        self.headers.get("x-oss-last-access-time").unwrap_or("")
    }
}

// ===== delete_object =====

/// Request for [`Client::delete_object`](crate::client::Client::delete_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteObjectRequest;
///
/// let request = DeleteObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct DeleteObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object to delete.
    pub key: Option<String>,
    /// VersionId used to reference a specific version of the object.
    /// Used to permanently delete a specific version of an object in a versioned bucket.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteObjectRequest {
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

impl DeleteObjectRequest {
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
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct DeleteObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl DeleteObjectResult {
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

    /// Indicates whether the object was a delete marker.
    /// Returns true if the object was a delete marker.
    ///
    /// Returns `false` when the server did not return this value.
    #[inline]
    pub fn delete_marker(&self) -> bool {
        self.headers.as_bool_or("x-oss-delete-marker", false)
    }

    /// The version ID of the object that was deleted or the version ID of the
    /// delete marker that was created.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }
}

// ===== copy_object =====

/// Request for [`Client::copy_object`](crate::client::Client::copy_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::CopyObjectRequest;
///
/// let request = CopyObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct CopyObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// Specifies whether to overwrite the target object if it already exists.
    /// Valid values: true and false
    pub forbid_overwrite: Option<String>,
    /// Specifies the ETag value to match against the source object.
    pub copy_source_if_match: Option<String>,
    /// Specifies the ETag value to match against the source object (should not match).
    pub copy_source_if_none_match: Option<String>,
    /// Specifies the time to compare with the modification time of the source object.
    /// If the source object has not been modified since this time, the copy operation proceeds.
    pub copy_source_if_unmodified_since: Option<String>,
    /// Specifies the time to compare with the modification time of the source object.
    /// If the source object has been modified since this time, the copy operation proceeds.
    pub copy_source_if_modified_since: Option<String>,
    /// Specifies how to handle metadata during the copy operation.
    /// Valid values: COPY (default) and REPLACE
    pub metadata_directive: Option<String>,
    /// The encryption method on the server side when the target object is created.
    /// Valid values: AES256, KMS, SM4.
    pub server_side_encryption: Option<String>,
    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    /// This header is valid only when the x-oss-server-side-encryption
    /// header is set to KMS.
    pub server_side_encryption_key_id: Option<String>,
    /// The access control list (ACL) of the target object.
    pub object_acl: Option<String>,
    /// The storage class of the target object.
    pub storage_class: Option<String>,
    /// The tags that are specified for the target object using a key-value pair.
    pub tagging: Option<String>,
    /// Specifies how to handle object tagging during the copy operation.
    pub tagging_directive: Option<String>,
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
    /// User-defined metadata for the target object, serialized as `x-oss-meta-*`
    /// request headers. Honored when `metadata_directive` is `REPLACE`.
    pub metadata: HashMap<String, String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl CopyObjectRequest {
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

impl CopyObjectRequest {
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
    pub fn with_forbid_overwrite(mut self, forbid_overwrite: impl Into<String>) -> Self {
        self.forbid_overwrite = Some(forbid_overwrite.into());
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
    pub fn with_metadata_directive(mut self, metadata_directive: impl Into<String>) -> Self {
        self.metadata_directive = Some(metadata_directive.into());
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
    pub fn with_server_side_encryption_key_id(
        mut self,
        server_side_encryption_key_id: impl Into<String>,
    ) -> Self {
        self.server_side_encryption_key_id = Some(server_side_encryption_key_id.into());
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
    pub fn with_tagging(mut self, tagging: impl Into<String>) -> Self {
        self.tagging = Some(tagging.into());
        self
    }

    #[inline]
    pub fn with_tagging_directive(mut self, tagging_directive: impl Into<String>) -> Self {
        self.tagging_directive = Some(tagging_directive.into());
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
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }
}

/// The result for the CopyObject operation.
///
/// Values are evaluated lazily: `etag`/`last_modified_time` prefer the parsed
/// XML body and fall back to the response headers; the remaining getters read
/// the headers directly. Every getter returns a default when the value is
/// absent.
#[derive(Debug, Default)]
pub struct CopyObjectResult {
    /// The parsed `<CopyObjectResult>` XML body, or `None` when the response
    /// carries no (parseable) body.
    pub(crate) xml_body: Option<CopyObjectResultXml>,
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl CopyObjectResult {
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

    /// The ETag of the copied object.
    ///
    /// Prefers the XML body value, falls back to the `ETag` header.
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.xml_body
            .as_ref()
            .and_then(|x| x.etag.as_deref())
            .unwrap_or_else(|| self.headers.get("ETag").unwrap_or(""))
    }

    /// The last modified time of the copied object.
    ///
    /// Prefers the `<LastModified>` element of the XML body, falls back to the
    /// `LastModified` header. Returns `None` when the value is absent or is not
    /// a readable time.
    #[inline]
    pub fn last_modified_time(&self) -> Option<DateTime<Utc>> {
        self.xml_body
            .as_ref()
            .and_then(|x| x.last_modified)
            .or_else(|| self.headers.as_http_date("LastModified"))
    }

    /// The version ID of the copied object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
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

    /// The 64-bit CRC value of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn hash_crc64(&self) -> &str {
        self.headers.get("x-oss-hash-crc64ecma").unwrap_or("")
    }
}

/// The XML wire-format body (`<CopyObjectResult>`) of the CopyObject response.
///
/// Used only by the transform layer; read the parsed values through
/// [`CopyObjectResult`].
#[derive(Debug, Serialize, Deserialize, Default)]
#[serde(rename = "CopyObjectResult")]
pub struct CopyObjectResultXml {
    /// The entity tag (ETag) of the destination object.
    #[serde(rename = "ETag", skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,

    /// The time when the destination object was last modified, read from the
    /// RFC3339 `<LastModified>` element.
    #[serde(
        rename = "LastModified",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified: Option<DateTime<Utc>>,
}

// ===== delete_multiple_objects =====

/// Request for [`Client::delete_multiple_objects`](crate::client::Client::delete_multiple_objects).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteMultipleObjectsRequest;
///
/// let request = DeleteMultipleObjectsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteMultipleObjectsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The delete configuration carried in the `<Delete>` XML request body:
    /// the objects to delete and the quiet return mode.
    pub delete: Option<Delete>,
    /// The encoding type of the object names in the response. Valid value: url
    pub encoding_type: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteMultipleObjectsRequest {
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

impl DeleteMultipleObjectsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_delete(mut self, delete: Delete) -> Self {
        self.delete = Some(delete);
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }
}

/// The XML wire-format body of the DeleteMultipleObjects response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`DeleteMultipleObjectsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct DeleteMultipleObjectsResultXml {
    /// The container that stores information about the deleted objects.
    #[serde(rename = "Deleted", default)]
    pub deleted_objects: Vec<DeleteInfo>,

    /// The encoding type of the name of the deleted object in the response.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,
}

/// The result for the DeleteMultipleObjects operation.
///
/// The getters collapse a missing value to `""`.
#[derive(Debug, Default)]
pub struct DeleteMultipleObjectsResult {
    /// The container that stores information about the deleted objects.
    pub(crate) deleted_objects: Vec<DeleteInfo>,

    /// The encoding type of the name of the deleted object in the response.
    pub(crate) encoding_type: Option<String>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteMultipleObjectsResult {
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

    /// The container that stores information about the deleted objects.
    #[inline]
    pub fn deleted_objects(&self) -> &Vec<DeleteInfo> {
        &self.deleted_objects
    }

    /// The encoding type of the name of the deleted object in the response, or
    /// `""` when the server did not return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }
}

/// The `<Delete>` request body of [`DeleteMultipleObjectsRequest`], nesting the
/// object list and quiet mode.
#[derive(Debug, Default, Serialize)]
pub struct Delete {
    /// The objects to delete.
    #[serde(rename = "Object")]
    pub objects: Vec<ObjectIdentifier>,
    /// Whether to enable the quiet return mode. Valid values: true, false.
    #[serde(rename = "Quiet", skip_serializing_if = "Option::is_none")]
    pub quiet: Option<bool>,
}

/// Identifies an object to delete (the `<Object>` element of [`Delete`]).
#[derive(Debug, Default, Serialize)]
pub struct ObjectIdentifier {
    /// The name of the object.
    #[serde(rename = "Key")]
    pub key: String,

    /// The version ID of the source object.
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

/// The information about a deleted object, serialized as the `<Deleted>` XML
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DeleteInfo {
    /// The name of the object.
    #[serde(rename = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// The version ID of the source object.
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,

    /// Indicates whether the deleted version is a delete marker.
    #[serde(rename = "DeleteMarker", skip_serializing_if = "Option::is_none")]
    pub delete_marker: Option<bool>,

    /// The version ID of the delete marker.
    #[serde(
        rename = "DeleteMarkerVersionId",
        skip_serializing_if = "Option::is_none"
    )]
    pub delete_marker_version_id: Option<String>,
}

// ===== get_object_meta =====

/// Request for [`Client::get_object_meta`](crate::client::Client::get_object_meta).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetObjectMetaRequest;
///
/// let request = GetObjectMetaRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct GetObjectMetaRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the source object.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetObjectMetaRequest {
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

impl GetObjectMetaRequest {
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
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct GetObjectMetaResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl GetObjectMetaResult {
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

    /// Size of the object body in bytes.
    ///
    /// Returns -1 when the server did not return this value.
    #[inline]
    pub fn content_length(&self) -> i64 {
        self.headers.as_i64_or("Content-Length", -1)
    }

    /// The entity tag (ETag) of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.headers.get("ETag").unwrap_or("")
    }

    /// The time when the object was transitioned.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn transition_time(&self) -> &str {
        self.headers.get("x-oss-transition-time").unwrap_or("")
    }

    /// The last access time of the object.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn last_access_time(&self) -> &str {
        self.headers.get("x-oss-last-access-time").unwrap_or("")
    }

    /// The time when the object was last modified.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn last_modified(&self) -> &str {
        self.headers.get("Last-Modified").unwrap_or("")
    }

    /// The time when the object was last modified, as a timestamp instead of
    /// the raw header text.
    ///
    /// Returns `None` when the header is absent or is not an HTTP-date.
    #[inline]
    pub fn last_modified_time(&self) -> Option<DateTime<Utc>> {
        self.headers.as_http_date("Last-Modified")
    }

    /// The time when the object was sealed.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn sealed_time(&self) -> &str {
        self.headers.get("x-oss-sealed-time").unwrap_or("")
    }

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }
}

// ===== append_object =====

/// Request for [`Client::append_object`](crate::client::Client::append_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::AppendObjectRequest;
///
/// let request = AppendObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Clone, Default)]
pub struct AppendObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The position from which the AppendObject operation starts.
    /// Each time an AppendObject operation succeeds, the x-oss-next-append-position
    /// header is included in the response to specify the position from which the
    /// next AppendObject operation starts. The value of position in the first
    /// AppendObject operation performed on an object must be 0.
    pub position: Option<i64>,
    /// Object data.
    pub body: Option<Arc<dyn ByteContent>>,
    /// Reports the byte-level progress of the upload. Not sent to the service.
    pub progress: Option<ProgressCallback>,
    /// The initial CRC64 value used to check the upload, not sent to the service.
    /// Pass 0 for the first append, and the CRC64 of the previous
    /// [`AppendObjectResult`] for a subsequent one.
    /// When it is set and the upload CRC64 check is enabled, the client compares
    /// the CRC64 it computed with the one the server states.
    pub init_hash_crc64: Option<u64>,
    /// The caching behavior of the web page when the object is downloaded.
    pub cache_control: Option<String>,
    /// The method that is used to access the object.
    pub content_disposition: Option<String>,
    /// The method that is used to encode the object.
    pub content_encoding: Option<String>,
    /// The size of the data in the HTTP message body. Unit: bytes.
    pub content_length: Option<u64>,
    /// The MD5 hash of the object that you want to upload.
    pub content_md5: Option<String>,
    /// A standard MIME type describing the format of the contents.
    pub content_type: Option<String>,
    /// The expiration time of the cache in UTC.
    pub expires: Option<String>,
    /// Specifies whether the AppendObject operation overwrites an existing object
    /// that has the same name. Valid values: true and false.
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
    /// The access control list (ACL) of the object.
    pub object_acl: Option<String>,
    /// The storage class of the object.
    pub storage_class: Option<String>,
    /// The tags that are specified for the object using a key-value pair.
    /// You can specify multiple tags for an object. Example: TagA=A&TagB=B.
    pub tagging: Option<String>,
    /// Specify the speed limit value. The speed limit value ranges from 245760
    /// to 838860800, with a unit of bit/s.
    pub traffic_limit: Option<u64>,
    /// User-defined metadata, serialized as `x-oss-meta-*` request headers.
    pub metadata: HashMap<String, String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl AppendObjectRequest {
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

impl AppendObjectRequest {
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
    pub fn with_position(mut self, position: i64) -> Self {
        self.position = Some(position);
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
    pub fn with_init_hash_crc64(mut self, init_hash_crc64: u64) -> Self {
        self.init_hash_crc64 = Some(init_hash_crc64);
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
    pub fn with_content_length(mut self, content_length: u64) -> Self {
        self.content_length = Some(content_length);
        self
    }

    #[inline]
    pub fn with_content_md5(mut self, content_md5: impl Into<String>) -> Self {
        self.content_md5 = Some(content_md5.into());
        self
    }

    #[inline]
    pub fn with_content_type(mut self, content_type: impl Into<String>) -> Self {
        self.content_type = Some(content_type.into());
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
    pub fn with_tagging(mut self, tagging: impl Into<String>) -> Self {
        self.tagging = Some(tagging.into());
        self
    }

    #[inline]
    pub fn with_traffic_limit(mut self, traffic_limit: u64) -> Self {
        self.traffic_limit = Some(traffic_limit);
        self
    }

    #[inline]
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }
}

/// The result for the AppendObject operation.
#[derive(Debug, Default)]
pub struct AppendObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl AppendObjectResult {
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

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn hash_crc64(&self) -> &str {
        self.headers.get("x-oss-hash-crc64ecma").unwrap_or("")
    }

    /// The 64-bit CRC value of the object as a number, which is what the next
    /// append needs as its initial CRC64.
    ///
    /// Returns 0 when the server did not return the header, or returned a value
    /// that is not a number.
    #[inline]
    pub fn hash_crc64_as_u64(&self) -> u64 {
        self.hash_crc64().parse().unwrap_or(0)
    }

    /// The position that must be provided in the next request, which is the
    /// current length of the object.
    ///
    /// Returns -1 when the server did not return this value.
    #[inline]
    pub fn next_position(&self) -> i64 {
        self.headers.as_i64_or("x-oss-next-append-position", -1)
    }

    /// The encryption method on the server side when an object is created.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn server_side_encryption(&self) -> &str {
        self.headers
            .get("x-oss-server-side-encryption")
            .unwrap_or("")
    }

    /// The server-side data encryption algorithm.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn server_side_data_encryption(&self) -> &str {
        self.headers
            .get("x-oss-server-side-data-encryption")
            .unwrap_or("")
    }

    /// The ID of the customer master key (CMK) that is managed by KMS.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn sse_kms_key_id(&self) -> &str {
        self.headers
            .get("x-oss-server-side-encryption-key-id")
            .unwrap_or("")
    }
}

// ===== seal_append_object =====

/// Request for [`Client::seal_append_object`](crate::client::Client::seal_append_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::SealAppendObjectRequest;
///
/// let request = SealAppendObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct SealAppendObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the appendable object.
    pub key: Option<String>,
    /// Used to specify the expected length of the file when the user wants to
    /// seal it.
    pub position: Option<i64>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl SealAppendObjectRequest {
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

impl SealAppendObjectRequest {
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
    pub fn with_position(mut self, position: i64) -> Self {
        self.position = Some(position);
        self
    }
}

/// The result for the SealAppendObject operation.
#[derive(Debug, Default)]
pub struct SealAppendObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl SealAppendObjectResult {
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

    /// The time when the object was sealed, in UTC.
    ///
    /// Returns "" when the server did not return this value.
    ///
    /// Read it as a timestamp with [`Headers::as_http_date`].
    #[inline]
    pub fn sealed_time(&self) -> &str {
        self.headers.get("x-oss-sealed-time").unwrap_or("")
    }
}

// ===== restore_object =====

/// Request for [`Client::restore_object`](crate::client::Client::restore_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::RestoreObjectRequest;
///
/// let request = RestoreObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct RestoreObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the object.
    pub version_id: Option<String>,
    /// The container that stores the restoration task parameter. When it is not
    /// included, the object is restored with the default settings of the
    /// storage class.
    pub restore_request: Option<RestoreRequest>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl RestoreObjectRequest {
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

impl RestoreObjectRequest {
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
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }

    #[inline]
    pub fn with_restore_request(mut self, restore_request: RestoreRequest) -> Self {
        self.restore_request = Some(restore_request);
        self
    }
}

/// The `<RestoreRequest>` request body of [`RestoreObjectRequest`].
#[derive(Debug, Default, Serialize)]
pub struct RestoreRequest {
    /// The duration within which the object remains in the restored state.
    /// Unit: days. Valid values: 1 to 7.
    #[serde(rename = "Days", skip_serializing_if = "Option::is_none")]
    pub days: Option<i64>,

    /// The container that stores the restoration priority configuration. The
    /// configuration takes effect only when the request is sent to restore a
    /// Cold Archive or Deep Cold Archive object. If it is not specified, the
    /// default restoration priority Standard is used.
    #[serde(rename = "JobParameters", skip_serializing_if = "Option::is_none")]
    pub job_parameters: Option<JobParameters>,
}

/// The restoration priority configuration, serialized as the `<JobParameters>`
/// element of [`RestoreRequest`].
#[derive(Debug, Default, Serialize)]
pub struct JobParameters {
    /// The restoration priority of a Cold Archive or Deep Cold Archive object.
    /// Valid values: Expedited, Standard, Bulk.
    #[serde(rename = "Tier", skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}

/// The result for the RestoreObject operation.
///
/// A successful request is answered `202 Accepted` when the object starts to
/// restore and `409 Conflict` when it is already being restored.
#[derive(Debug, Default)]
pub struct RestoreObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl RestoreObjectResult {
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

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }

    /// The restoration priority that the task runs at. The header is returned
    /// only for a Cold Archive or Deep Cold Archive object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn restore_priority(&self) -> &str {
        self.headers
            .get("x-oss-object-restore-priority")
            .unwrap_or("")
    }
}

// ===== clean_restored_object =====

/// Request for [`Client::clean_restored_object`](crate::client::Client::clean_restored_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::CleanRestoredObjectRequest;
///
/// let request = CleanRestoredObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct CleanRestoredObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the object.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl CleanRestoredObjectRequest {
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

impl CleanRestoredObjectRequest {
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
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }
}

/// The result for the CleanRestoredObject operation.
#[derive(Debug, Default)]
pub struct CleanRestoredObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl CleanRestoredObjectResult {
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

// ===== process_object =====

/// Request for [`Client::process_object`](crate::client::Client::process_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ProcessObjectRequest;
///
/// let request = ProcessObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct ProcessObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The full path of the object.
    pub key: Option<String>,
    /// The image or video processing instruction, such as
    /// `image/resize,w_100|sys/saveas,o_{base64 key},b_{base64 bucket}`.
    pub process: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ProcessObjectRequest {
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

impl ProcessObjectRequest {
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
    pub fn with_process(mut self, process: impl Into<String>) -> Self {
        self.process = Some(process.into());
        self
    }
}

/// The result for the ProcessObject operation.
#[derive(Debug, Default)]
pub struct ProcessObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
    pub(crate) body: String,
}

impl ProcessObjectResult {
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

    /// The raw JSON response body, which describes the saved object.
    #[inline]
    pub fn body(&self) -> &str {
        &self.body
    }
}

// ===== async_process_object =====

/// Request for [`Client::async_process_object`](crate::client::Client::async_process_object).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::AsyncProcessObjectRequest;
///
/// let request = AsyncProcessObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct AsyncProcessObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The full path of the object.
    pub key: Option<String>,
    /// The asynchronous processing instruction, such as
    /// `video/convert,f_mp4|sys/saveas,o_{base64 key},b_{base64 bucket}`.
    pub process: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl AsyncProcessObjectRequest {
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

impl AsyncProcessObjectRequest {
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
    pub fn with_process(mut self, process: impl Into<String>) -> Self {
        self.process = Some(process.into());
        self
    }
}

/// The result for the AsyncProcessObject operation.
#[derive(Debug, Default)]
pub struct AsyncProcessObjectResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
    pub(crate) body: String,
}

impl AsyncProcessObjectResult {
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

    /// The raw JSON response body, which describes the submitted task.
    #[inline]
    pub fn body(&self) -> &str {
        &self.body
    }
}
