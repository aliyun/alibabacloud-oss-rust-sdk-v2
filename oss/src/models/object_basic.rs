//! Object basic operations: put/get/head/delete/copy/meta and batch delete.

use crate::models::Owner;
use crate::models::{RequestCommon, ResultCommon};
use crate::utils::option_time_rfc3339_serde;
use crate::{BodyContent, BodyStream};
use alibabacloud_oss_sdk_rust_v2_api_model::{OssRequestModel, OssResultModel};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::SystemTime;

// ===== Shared object shapes =====

#[derive(Debug, Default, Deserialize)]
pub struct ObjectProperties {
    /// The name of the object.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The type of the object. Valid values: Normal, Multipart and Appendable.
    #[serde(rename = "Type")]
    pub obj_type: Option<String>,

    /// The size of the returned object. Unit: bytes.
    #[serde(rename = "Size")]
    pub size: i64,

    /// The entity tag (ETag). An ETag is created when an object is created to
    /// identify the content of the object.
    #[serde(rename = "ETag")]
    pub etag: Option<String>,

    /// The time when the returned objects were last modified.
    #[serde(rename = "LastModified", with = "option_time_rfc3339_serde")]
    pub last_modified: Option<SystemTime>,

    /// The storage class of the object.
    #[serde(rename = "StorageClass")]
    pub storage_class: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    /// The restoration status of the object.
    #[serde(rename = "RestoreInfo")]
    pub restore_info: Option<String>,
}

// ===== put_object =====

#[derive(Default, OssRequestModel)]
pub struct PutObjectRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The caching behavior of the web page when the object is downloaded.
    #[field(type = "header", rename = "Cache-Control")]
    pub cache_control: Option<String>,

    /// The method that is used to access the object.
    #[field(type = "header", rename = "Content-Disposition")]
    pub content_disposition: Option<String>,

    /// The method that is used to encode the object.
    #[field(type = "header", rename = "Content-Encoding")]
    pub content_encoding: Option<String>,

    /// The size of the data in the HTTP message body. Unit: bytes.
    #[field(type = "header", rename = "Content-Length")]
    pub content_length: Option<u64>,

    /// The MD5 hash of the object that you want to upload.
    #[field(type = "header", rename = "Content-MD5")]
    pub content_md5: Option<String>,

    /// A standard MIME type describing the format of the contents.
    #[field(type = "header", rename = "Content-Type")]
    pub content_type: Option<String>,

    /// The expiration time of the cache in UTC.
    #[field(type = "header", rename = "Expires")]
    pub expires: Option<String>,

    /// Specifies whether the object that is uploaded by calling the PutObject
    /// operation overwrites an existing object that has the same name.
    /// Valid values: true and false
    #[field(type = "header", rename = "x-oss-forbid-overwrite")]
    pub forbid_overwrite: Option<String>,

    /// The encryption method on the server side when an object is created.
    /// Valid values: AES256 and KMS
    #[field(type = "header", rename = "x-oss-server-side-encryption")]
    pub server_side_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS). This header is valid only when the
    /// x-oss-server-side-encryption header is set to KMS.
    #[field(type = "header", rename = "x-oss-server-side-data-encryption")]
    pub server_side_data_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    #[field(type = "header", rename = "x-oss-server-side-encryption-key-id")]
    pub sse_kms_key_id: Option<String>,

    /// The access control list (ACL) of the object.
    #[field(type = "header", rename = "x-oss-object-acl")]
    pub object_acl: String,

    /// The storage class of the object.
    #[field(type = "header", rename = "x-oss-storage-class")]
    pub storage_class: String,

    /// The metadata of the object that you want to upload.
    // #[field(type = "header", rename = "x-oss-object-meta-")]
    // pub metadata: HashMap<String, String>, // TODO `input:"header,x-oss-meta-,usermeta"`

    /// The tags that are specified for the object using a key-value pair.
    /// You can specify multiple tags for an object. Example: TagA=A&TagB=B.
    #[field(type = "header", rename = "x-oss-tagging")]
    pub tagging: Option<String>,

    /// A callback parameter is a Base64-encoded string that contains multiple
    /// fields in the JSON format.
    #[field(type = "header", rename = "x-oss-callback")]
    pub callback: Option<String>,

    /// Configure custom parameters by using the callback-var parameter.
    #[field(type = "header", rename = "x-oss-callback-var")]
    pub callback_var: Option<String>,

    /// Specify the speed limit value. The speed limit value ranges from 245760
    /// to 838860800, with a unit of bit/s.
    #[field(type = "header", rename = "x-oss-traffic-limit")]
    pub traffic_limit: Option<u64>,

    /// Object data.
    pub body: Option<BodyContent>, /* TODO find if rust supports Seek at
                                    * runtime */

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct PutObjectResult {
    /// Content-Md5 for the uploaded object.
    #[field(type = "header", rename = "Content-Md5")]
    pub content_md5: Option<String>,

    /// Entity tag for the uploaded object.
    #[field(type = "header", rename = "ETag")]
    pub etag: Option<String>,

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    #[field(type = "header", rename = "x-oss-hash-crc64ecma")]
    pub hash_crc64: Option<String>,

    /// Version of the object.
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    /// Callback result
    pub callback_result: HashMap<String, Box<dyn std::any::Any>>,

    /// Common result fields
    pub common: ResultCommon,
}

// ===== get_object =====

#[derive(Default, OssRequestModel)]
pub struct GetObjectRequest {
    /// The name of the bucket.
    #[field(type = "header", rename = "Bucket")]
    pub bucket: String,

    /// The name of the object.
    #[field(type = "header", rename = "Key")]
    pub key: String,

    /// If the ETag specified in the request matches the ETag value of the
    /// object, the object and 200 OK are returned. Otherwise, 412
    /// Precondition Failed is returned.
    #[field(type = "header", rename = "If-Match")]
    pub if_match: Option<String>,

    /// If the ETag specified in the request does not match the ETag value of
    /// the object, the object and 200 OK are returned. Otherwise, 304 Not
    /// Modified is returned.
    #[field(type = "header", rename = "If-None-Match")]
    pub if_none_match: Option<String>,

    /// If the time specified in this header is earlier than the object modified
    /// time or is invalid, the object and 200 OK are returned. Otherwise,
    /// 304 Not Modified is returned. The time must be in GMT. Example: Fri,
    /// 13 Nov 2015 14:47:53 GMT.
    #[field(type = "header", rename = "If-Modified-Since")]
    pub if_modified_since: Option<String>,

    /// If the time specified in this header is the same as or later than the
    /// object modified time, the object and 200 OK are returned. Otherwise,
    /// 412 Precondition Failed is returned. The time must be in GMT.
    /// Example: Fri, 13 Nov 2015 14:47:53 GMT.
    #[field(type = "header", rename = "If-Unmodified-Since")]
    pub if_unmodified_since: Option<String>,

    /// The content range of the object to be returned.
    /// If the value of Range is valid, the total size of the object and the
    /// content range are returned. For example, `Range: bytes=0-9`
    /// indicates that the range of data returned is the first 10 bytes.
    /// However, if the value of Range is invalid, the entire object is
    /// returned, and the response does not include the Content-Range
    /// parameter.
    #[field(type = "header", rename = "Range")]
    pub range: Option<String>,

    /// Specify standard behaviors to download data by range
    /// If the value is "standard", the download behavior is modified when the
    /// specified range is not within the valid range. For an object whose
    /// size is 1,000 bytes:
    /// 1) If you set Range: bytes to 500-2000, the value at the end of the
    ///    range is invalid.
    /// In this case, OSS returns HTTP status code 206 and the data that is
    /// within the range of byte 500 to byte 999.
    /// 2) If you set Range: bytes to 1000-2000, the value at the start of the
    ///    range is invalid.
    /// In this case, OSS returns HTTP status code 416 and the InvalidRange
    /// error code.
    #[field(type = "header", rename = "x-oss-range-behavior")]
    pub range_behavior: Option<String>,

    /// The cache-control header to be returned in the response.
    #[field(type = "query", rename = "response-cache-control")]
    pub response_cache_control: Option<String>,

    /// The content-disposition header to be returned in the response.
    #[field(type = "query", rename = "response-content-disposition")]
    pub response_content_disposition: Option<String>,

    /// The content-encoding header to be returned in the response.
    #[field(type = "query", rename = "response-content-encoding")]
    pub response_content_encoding: Option<String>,

    /// The content-language header to be returned in the response.
    #[field(type = "query", rename = "response-content-language")]
    pub response_content_language: Option<String>,

    /// The content-type header to be returned in the response.
    #[field(type = "query", rename = "response-content-type")]
    pub response_content_type: Option<String>,

    /// The expires header to be returned in the response.
    #[field(type = "query", rename = "response-expires")]
    pub response_expires: Option<String>,

    /// VersionId used to reference a specific version of the object.
    #[field(type = "query", rename = "versionId")]
    pub version_id: Option<String>,

    /// Specify the speed limit value. The speed limit value ranges from 245760
    /// to 838860800, with a unit of bit/s.
    #[field(type = "header", rename = "x-oss-traffic-limit")]
    pub traffic_limit: Option<u64>,

    /// Image processing parameters
    #[field(type = "query", rename = "x-oss-process")]
    pub process: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Default, OssResultModel)]
pub struct GetObjectResult {
    /// Size of the body in bytes. -1 indicates that the Content-Length does not
    /// exist.
    #[field(type = "header", rename = "Content-Length")]
    pub content_length: Option<u64>,

    /// The portion of the object returned in the response.
    #[field(type = "header", rename = "Content-Range")]
    pub content_range: Option<String>,

    /// A standard MIME type describing the format of the object data.
    #[field(type = "header", rename = "Content-Type")]
    pub content_type: Option<String>,

    /// The entity tag (ETag). An ETag is created when an object is created to
    /// identify the content of the object.
    #[field(type = "header", rename = "ETag")]
    pub etag: Option<String>,

    /// The time when the returned objects were last modified.
    #[field(type = "header", rename = "Last-Modified")]
    pub last_modified: Option<String>,

    /// The storage class of the object.
    #[field(type = "header", rename = "x-oss-storage-class")]
    pub storage_class: Option<String>,

    /// Content-Md5 for the uploaded object.
    #[field(type = "header", rename = "Content-MD5")]
    pub content_md5: Option<String>,

    /// A map of metadata to store with the object.
    // #[field(type = "header", rename = "x-oss-meta-")]
    // pub metadata: HashMap<String, String>,

    /// If the requested object is encrypted by using a server-side encryption
    /// algorithm based on entropy encoding, OSS automatically decrypts the
    /// object and returns the decrypted object after OSS receives the GetObject
    /// request. The x-oss-server-side-encryption header is included in the
    /// response to indicate the encryption algorithm used to encrypt the
    /// object on the server.
    #[field(type = "header", rename = "x-oss-server-side-encryption")]
    pub server_side_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    #[field(type = "header", rename = "x-oss-server-side-data-encryption")]
    pub server_side_data_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    #[field(type = "header", rename = "x-oss-server-side-encryption-key-id")]
    pub sse_kms_key_id: Option<String>,

    /// The type of the object.
    #[field(type = "header", rename = "x-oss-object-type")]
    pub object_type: Option<String>,

    /// The position for the next append operation.
    /// If the type of the object is Appendable, this header is included in the
    /// response.
    #[field(type = "header", rename = "x-oss-next-append-position")]
    pub next_append_position: Option<String>,

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    #[field(type = "header", rename = "x-oss-hash-crc64ecma")]
    pub hash_crc64: Option<String>,

    /// The lifecycle information about the object.
    /// If lifecycle rules are configured for the object, this header is
    /// included in the response. This header contains the following
    /// parameters: expiry-date that indicates the expiration time of the
    /// object, and rule-id that indicates the ID of the matched lifecycle
    /// rule.
    #[field(type = "header", rename = "x-oss-expiration")]
    pub expiration: Option<String>,

    /// The status of the object when you restore an object.
    /// If the storage class of the bucket is Archive and a RestoreObject
    /// request is submitted,
    #[field(type = "header", rename = "x-oss-restore")]
    pub restore: Option<String>,

    /// The result of an event notification that is triggered for the object.
    #[field(type = "header", rename = "x-oss-process-status")]
    pub process_status: Option<String>,

    /// The number of tags added to the object.
    /// This header is included in the response only when you have read
    /// permissions on tags.
    #[field(type = "header", rename = "x-oss-tagging-count")]
    pub tagging_count: Option<u32>,

    /// Specifies whether the object retrieved was (true) or was not (false) a
    /// Delete Marker.
    #[field(type = "header", rename = "x-oss-delete-marker")]
    pub delete_marker: Option<bool>,

    /// Version of the object.
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    /// Object data.
    pub body: Option<BodyStream>,

    pub common: ResultCommon,
}

impl std::fmt::Debug for GetObjectResult {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GetObjectResult")
            .field("content_length", &self.content_length)
            .field("content_range", &self.content_range)
            .field("content_type", &self.content_type)
            .field("etag", &self.etag)
            .field("last_modified", &self.last_modified)
            .field("storage_class", &self.storage_class)
            .field("content_md5", &self.content_md5)
            .field("server_side_encryption", &self.server_side_encryption)
            .field(
                "server_side_data_encryption",
                &self.server_side_data_encryption,
            )
            .field("sse_kms_key_id", &self.sse_kms_key_id)
            .field("object_type", &self.object_type)
            .field("next_append_position", &self.next_append_position)
            .field("hash_crc64", &self.hash_crc64)
            .field("expiration", &self.expiration)
            .field("restore", &self.restore)
            .field("process_status", &self.process_status)
            .field("tagging_count", &self.tagging_count)
            .field("delete_marker", &self.delete_marker)
            .field("version_id", &self.version_id)
            .field("body_stream", &"<stream>") // Don't print the stream itself
            .field("common", &self.common)
            .finish()
    }
}

// Implement BodyDataReader for GetObjectResult
impl crate::client::BodyDataReader for GetObjectResult {
    fn take_body(&mut self) -> Option<crate::client::BodyStream> {
        self.body.take()
    }

    fn set_body(&mut self, body: Option<crate::client::BodyStream>) {
        self.body = body;
    }
}

// ===== head_object =====

#[derive(Debug, Default, OssRequestModel)]
pub struct HeadObjectRequest {
    /// The name of the bucket.
    #[field(type = "header", rename = "Bucket")]
    pub bucket: String,

    /// The name of the object.
    #[field(type = "header", rename = "Key")]
    pub key: String,

    /// If the ETag specified in the request matches the ETag value of the
    /// object, the object and 200 OK are returned. Otherwise, 412
    /// Precondition Failed is returned.
    #[field(type = "header", rename = "If-Match")]
    pub if_match: Option<String>,

    /// If the ETag specified in the request does not match the ETag value of
    /// the object, the object and 200 OK are returned. Otherwise, 304 Not
    /// Modified is returned.
    #[field(type = "header", rename = "If-None-Match")]
    pub if_none_match: Option<String>,

    /// If the time specified in this header is earlier than the object modified
    /// time or is invalid, the object and 200 OK are returned. Otherwise,
    /// 304 Not Modified is returned. The time must be in GMT. Example: Fri,
    /// 13 Nov 2015 14:47:53 GMT.
    #[field(type = "header", rename = "If-Modified-Since")]
    pub if_modified_since: Option<String>,

    /// If the time specified in this header is the same as or later than the
    /// object modified time, the object and 200 OK are returned. Otherwise,
    /// 412 Precondition Failed is returned. The time must be in GMT.
    /// Example: Fri, 13 Nov 2015 14:47:53 GMT.
    #[field(type = "header", rename = "If-Unmodified-Since")]
    pub if_unmodified_since: Option<String>,

    /// VersionId used to reference a specific version of the object.
    #[field(type = "query", rename = "versionId")]
    pub version_id: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct HeadObjectResult {
    /// Size of the body in bytes. -1 indicates that the Content-Length does not
    /// exist.
    #[field(type = "header", rename = "Content-Length")]
    pub content_length: Option<u64>,

    /// A standard MIME type describing the format of the object data.
    #[field(type = "header", rename = "Content-Type")]
    pub content_type: Option<String>,

    /// The entity tag (ETag). An ETag is created when an object is created to
    /// identify the content of the object.
    #[field(type = "header", rename = "ETag")]
    pub etag: Option<String>,

    /// The time when the returned objects were last modified.
    #[field(type = "header", rename = "Last-Modified")]
    pub last_modified: Option<String>,

    /// The storage class of the object.
    #[field(type = "header", rename = "x-oss-storage-class")]
    pub storage_class: Option<String>,

    /// Content-Md5 for the uploaded object.
    #[field(type = "header", rename = "Content-MD5")]
    pub content_md5: Option<String>,

    /// If the requested object is encrypted by using a server-side encryption
    /// algorithm based on entropy encoding, OSS automatically decrypts the
    /// object and returns the decrypted object after OSS receives the GetObject
    /// request. The x-oss-server-side-encryption header is included in the
    /// response to indicate the encryption algorithm used to encrypt the
    /// object on the server.
    #[field(type = "header", rename = "x-oss-server-side-encryption")]
    pub server_side_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    #[field(type = "header", rename = "x-oss-server-side-data-encryption")]
    pub server_side_data_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    #[field(type = "header", rename = "x-oss-server-side-encryption-key-id")]
    pub sse_kms_key_id: Option<String>,

    /// The type of the object.
    #[field(type = "header", rename = "x-oss-object-type")]
    pub object_type: Option<String>,

    /// The position for the next append operation.
    /// If the type of the object is Appendable, this header is included in the
    /// response.
    #[field(type = "header", rename = "x-oss-next-append-position")]
    pub next_append_position: Option<String>,

    /// The 64-bit CRC value of the object.
    /// This value is calculated based on the ECMA-182 standard.
    #[field(type = "header", rename = "x-oss-hash-crc64ecma")]
    pub hash_crc64: Option<String>,

    /// The lifecycle information about the object.
    /// If lifecycle rules are configured for the object, this header is
    /// included in the response. This header contains the following
    /// parameters: expiry-date that indicates the expiration time of the
    /// object, and rule-id that indicates the ID of the matched lifecycle
    /// rule.
    #[field(type = "header", rename = "x-oss-expiration")]
    pub expiration: Option<String>,

    /// The status of the object when you restore an object.
    /// If the storage class of the bucket is Archive and a RestoreObject
    /// request is submitted,
    #[field(type = "header", rename = "x-oss-restore")]
    pub restore: Option<String>,

    /// The result of an event notification that is triggered for the object.
    #[field(type = "header", rename = "x-oss-process-status")]
    pub process_status: Option<String>,

    /// The number of tags added to the object.
    /// This header is included in the response only when you have read
    /// permissions on tags.
    #[field(type = "header", rename = "x-oss-tagging-count")]
    pub tagging_count: Option<u32>,

    /// Specifies whether the object retrieved was (true) or was not (false) a
    /// Delete Marker.
    #[field(type = "header", rename = "x-oss-delete-marker")]
    pub delete_marker: Option<bool>,

    /// Version of the object.
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    /// The time when the object was sealed.
    #[field(type = "header", rename = "x-oss-sealed-time")]
    pub sealed_time: Option<String>,

    /// The time when the object was transitioned.
    #[field(type = "header", rename = "x-oss-transition-time")]
    pub transition_time: Option<String>,

    /// The last access time of the object.
    #[field(type = "header", rename = "x-oss-last-access-time")]
    pub last_access_time: Option<String>,

    pub common: ResultCommon,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_head_object_request_creation() {
        let request = HeadObjectRequest {
            bucket: "test-bucket".to_string(),
            key: "test-key".to_string(),
            if_match: Some("test-etag".to_string()),
            ..Default::default()
        };

        assert_eq!(request.bucket, "test-bucket");
        assert_eq!(request.key, "test-key");
        assert_eq!(request.if_match, Some("test-etag".to_string()));
    }

    #[test]
    fn test_head_object_result_creation() {
        let result = HeadObjectResult {
            content_length: Some(1024),
            content_type: Some("text/plain".to_string()),
            etag: Some("\"test-etag\"".to_string()),
            ..Default::default()
        };

        assert_eq!(result.content_length, Some(1024));
        assert_eq!(result.content_type, Some("text/plain".to_string()));
        assert_eq!(result.etag, Some("\"test-etag\"".to_string()));
    }
}

// ===== delete_object =====

#[derive(Debug, Default, OssRequestModel)]
pub struct DeleteObjectRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object to delete.
    pub key: String,

    /// VersionId used to reference a specific version of the object.
    /// Used to permanently delete a specific version of an object in a versioned bucket.
    #[field(type = "query", rename = "versionId")]
    pub version_id: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    /// Common request fields
    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct DeleteObjectResult {
    /// Indicates whether the object was a delete marker.
    /// Returns true if the object was a delete marker.
    #[field(type = "header", rename = "x-oss-delete-marker")]
    pub delete_marker: Option<bool>,

    /// The version ID of the object that was deleted or the version ID of the
    /// delete marker that was created.
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    /// Common result fields
    pub common: ResultCommon,
}

// ===== copy_object =====

#[derive(Debug, Default, OssRequestModel)]
pub struct CopyObjectRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The source of the copy operation in the format `/SourceBucketName/SourceObjectName`
    /// or `/SourceBucketName/SourceObjectName?versionId=xxx` to specify a version.
    #[field(type = "header", rename = "x-oss-copy-source")]
    pub copy_source: String,

    /// Specifies whether to overwrite the target object if it already exists.
    /// Valid values: true and false
    #[field(type = "header", rename = "x-oss-forbid-overwrite")]
    pub forbid_overwrite: Option<String>,

    /// Specifies the ETag value to match against the source object.
    #[field(type = "header", rename = "x-oss-copy-source-if-match")]
    pub copy_source_if_match: Option<String>,

    /// Specifies the ETag value to match against the source object (should not match).
    #[field(type = "header", rename = "x-oss-copy-source-if-none-match")]
    pub copy_source_if_none_match: Option<String>,

    /// Specifies the time to compare with the modification time of the source object.
    /// If the source object was modified after this time, the copy operation proceeds.
    #[field(type = "header", rename = "x-oss-copy-source-if-unmodified-since")]
    pub copy_source_if_unmodified_since: Option<String>,

    /// Specifies the time to compare with the modification time of the source object.
    /// If the source object was modified before this time, the copy operation proceeds.
    #[field(type = "header", rename = "x-oss-copy-source-if-modified-since")]
    pub copy_source_if_modified_since: Option<String>,

    /// Specifies how to handle metadata during the copy operation.
    /// Valid values: COPY (default) and REPLACE
    #[field(type = "header", rename = "x-oss-metadata-directive")]
    pub metadata_directive: Option<String>,

    /// The encryption method on the server side when the target object is created.
    #[field(type = "header", rename = "x-oss-server-side-encryption")]
    pub server_side_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by KMS.
    #[field(type = "header", rename = "x-oss-server-side-encryption-key-id")]
    pub server_side_encryption_key_id: Option<String>,

    /// The access control list (ACL) of the target object.
    #[field(type = "header", rename = "x-oss-object-acl")]
    pub object_acl: Option<String>,

    /// The storage class of the target object.
    #[field(type = "header", rename = "x-oss-storage-class")]
    pub storage_class: Option<String>,

    /// The tags that are specified for the target object using a key-value pair.
    #[field(type = "header", rename = "x-oss-tagging")]
    pub tagging: Option<String>,

    /// Specifies how to handle object tagging during the copy operation.
    #[field(type = "header", rename = "x-oss-tagging-directive")]
    pub tagging_directive: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    /// Common request fields
    pub common: RequestCommon,
}

// Main result structure for API
#[derive(Debug, Default, OssResultModel)]
pub struct CopyObjectResult {
    /// The ETag of the copied object
    #[field(type = "header", rename = "ETag")]
    pub etag: Option<String>,

    /// The last modified time of the copied object
    #[field(type = "header", rename = "LastModified")]
    pub last_modified: Option<String>,

    /// The version ID of the copied object
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    /// The version ID of the source object that was copied
    #[field(type = "header", rename = "x-oss-copy-source-version-id")]
    pub copy_source_version_id: Option<String>,

    /// The 64-bit CRC value of the object
    #[field(type = "header", rename = "x-oss-hash-crc64ecma")]
    pub hash_crc64: Option<String>,

    /// Common result fields
    pub common: ResultCommon,
}

/// Struct to parse the XML response
#[derive(Debug, Deserialize, Default)]
#[serde(rename = "CopyObjectResult")]
pub struct CopyObjectResultBody {
    #[serde(rename = "ETag")]
    pub etag: Option<String>,

    #[serde(rename = "LastModified")]
    pub last_modified: Option<String>,
}

// ===== delete_multiple_objects =====

#[derive(Debug, Default, Serialize, OssRequestModel)]
pub struct DeleteMultipleObjectsRequest {
    /// The name of the bucket.
    #[serde(skip)]
    pub bucket: String,

    /// The encoding type of the object names in the response. Valid value: url
    #[serde(skip)]
    #[field(type = "query", rename = "encoding-type")]
    pub encoding_type: Option<String>,

    /// The size of the data in the HTTP message body. Unit: bytes.
    #[serde(skip)]
    #[field(type = "header", rename = "Content-Length")]
    pub content_length: Option<u64>,

    /// The container that stores information about you want to delete objects.
    #[serde(rename = "Object")]
    pub objects: Vec<DeleteObject>,

    /// Specifies whether to enable the Quiet return mode.
    /// The DeleteMultipleObjects operation provides the following return modes:
    /// Valid value: true, false
    #[serde(rename = "Quiet")]
    pub quiet: bool,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    #[serde(skip)]
    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
pub struct DeleteMultipleObjectsResult {
    /// The container that stores information about the deleted objects.
    #[serde(rename = "Deleted")]
    pub deleted_objects: Vec<DeleteInfo>,

    /// The encoding type of the name of the deleted object in the response.
    /// If encoding-type is specified in the request, the object name is encoded
    /// in the returned result.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    #[serde(skip)]
    pub common: ResultCommon,
}

#[derive(Debug, Default, Serialize)]
pub struct DeleteObject {
    /// The name of the object.
    // quick-xml already escapes text content; pre-escaping here would
    // double-escape special characters in object keys.
    #[serde(rename = "Key")]
    pub key: String,

    /// The version ID of the source object.
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct DeleteInfo {
    /// The name of the object.
    #[serde(rename = "Key")]
    pub key: String,

    /// The version ID of the source object.
    #[serde(rename = "VersionId")]
    pub version_id: Option<String>,

    /// Indicates whether the deleted version is a delete marker.
    #[serde(rename = "DeleteMarker")]
    pub delete_marker: Option<bool>,

    /// The version ID of the delete marker.
    #[serde(rename = "DeleteMarkerVersionId")]
    pub delete_marker_version_id: Option<String>,
}

// ===== get_object_meta =====

#[derive(Debug, Default, OssRequestModel)]
pub struct GetObjectMetaRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The version ID of the source object.
    #[field(type = "query", rename = "versionId")]
    pub version_id: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
pub struct GetObjectMetaResult {
    #[field(type = "header", rename = "Content-Length")]
    pub content_length: Option<u64>,

    #[field(type = "header", rename = "ETag")]
    pub etag: Option<String>,

    #[field(type = "header", rename = "x-oss-transition-time")]
    pub x_oss_transition_time: Option<String>,

    #[field(type = "header", rename = "x-oss-last-access-time")]
    pub x_oss_last_access_time: Option<String>,

    #[field(type = "header", rename = "Last-Modified")]
    pub last_modified: Option<String>,

    #[field(type = "header", rename = "x-oss-sealed-time")]
    pub x_oss_sealed_time: Option<String>,

    /// Version of the object.
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    #[serde(skip)]
    pub common: ResultCommon,
}
