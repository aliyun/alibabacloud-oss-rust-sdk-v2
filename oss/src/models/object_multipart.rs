//! Multipart upload operations.

use crate::models::{RequestCommon, ResultCommon};
use crate::BodyContent;
use alibabacloud_oss_sdk_rust_v2_api_model::{OssRequestModel, OssResultModel};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ===== initiate_multipart_upload =====

#[derive(Debug, Default, Serialize, OssRequestModel)]
pub struct InitiateMultipartUploadRequest {
    /// The name of the bucket.
    #[serde(skip)]
    pub bucket: String,

    /// The name of the object.
    #[serde(skip)]
    pub key: String,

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
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-range-behavior")]
    pub range_behavior: Option<String>,

    /// The caching behavior of the web page when the object is downloaded.
    #[serde(skip)]
    #[field(type = "header", rename = "Cache-Control")]
    pub cache_control: Option<String>,

    /// The method that is used to access the object.
    #[serde(skip)]
    #[field(type = "header", rename = "Content-Disposition")]
    pub content_disposition: Option<String>,

    /// The method that is used to encode the object.
    #[serde(skip)]
    #[field(type = "header", rename = "Content-Encoding")]
    pub content_encoding: Option<String>,

    /// The expiration time of the cache in UTC.
    #[serde(skip)]
    #[field(type = "header", rename = "Expires")]
    pub expires: Option<String>,

    /// Specifies whether the object that is uploaded by calling the InitiateMultipartUpload
    /// operation overwrites an existing object that has the same name.
    /// Valid values: true and false
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-forbid-overwrite")]
    pub forbid_overwrite: Option<String>,

    /// The encryption method on the server side when an object is created.
    /// Valid values: AES256 and KMS
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-server-side-encryption")]
    pub server_side_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS). This header is valid only when the
    /// x-oss-server-side-encryption header is set to KMS.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-server-side-data-encryption")]
    pub server_side_data_encryption: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by Key
    /// Management Service (KMS).
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-server-side-encryption-key-id")]
    pub sse_kms_key_id: Option<String>,

    /// The access control list (ACL) of the object.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-object-acl")]
    pub object_acl: String,

    /// The storage class of the object.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-storage-class")]
    pub storage_class: String,

    /// The metadata of the object that you want to upload.
    // #[field(type = "header", rename = "x-oss-object-meta-")]
    // pub metadata: HashMap<String, String>, // TODO `input:"header,x-oss-meta-,usermeta"`

    /// The tags that are specified for the object using a key-value pair.
    /// You can specify multiple tags for an object. Example: TagA=A&TagB=B.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-tagging")]
    pub tagging: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    #[serde(skip)]
    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
#[serde(default)]
pub struct InitiateMultipartUploadResult {
    /// The container that stores the result of the Initiate Multipart Upload request.
    #[serde(rename = "InitiateMultipartUploadResult")]
    pub result: Option<InitiateMultipartUploadResultInner>,

    /// The bucket name of the multipart upload.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The key of the object for multipart upload.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The unique ID of the multipart upload event.
    #[serde(rename = "UploadId")]
    pub upload_id: Option<String>,

    /// The encoding type of the returned result.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// Common result fields
    #[serde(skip)]
    pub common: ResultCommon,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct InitiateMultipartUploadResultInner {
    /// The bucket name of the multipart upload.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The key of the object for multipart upload.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The unique ID of the multipart upload event.
    #[serde(rename = "UploadId")]
    pub upload_id: Option<String>,

    /// The encoding type of the returned result.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,
}

// ===== upload_part =====

#[derive(Default, OssRequestModel)]
pub struct UploadPartRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The part number of the part to upload.
    /// Each part has an identifier number (partNumber).
    /// Range: 1~10000
    #[field(type = "query", rename = "partNumber")]
    pub part_number: i32,

    /// The upload ID of the multipart upload.
    /// uploadId is used to uniquely identify which Object the uploaded Part belongs to.
    #[field(type = "query", rename = "uploadId")]
    pub upload_id: String,

    /// The data to upload as a part.
    pub body: Option<BodyContent>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct UploadPartResult {
    /// The MD5 hash of the part that was uploaded.
    #[field(type = "header", rename = "ETag")]
    pub etag: Option<String>,

    /// The MD5 hash of the part content.
    #[field(type = "header", rename = "Content-MD5")]
    pub content_md5: Option<String>,

    /// The 64-bit CRC value of the part.
    /// This value is calculated based on the ECMA-182 standard.
    #[field(type = "header", rename = "x-oss-hash-crc64ecma")]
    pub hash_crc64: Option<String>,

    /// Common result fields
    pub common: ResultCommon,
}

// ===== upload_part_copy =====

#[derive(Debug, Default, Serialize, OssRequestModel)]
pub struct UploadPartCopyRequest {
    /// The name of the destination bucket.
    #[serde(skip)]
    pub bucket: String,

    /// The name of the destination object.
    #[serde(skip)]
    pub key: String,

    /// The part number of the part to upload.
    /// Each part has an identifier number (partNumber).
    /// Range: 1~10000
    #[serde(skip)]
    #[field(type = "query", rename = "partNumber")]
    pub part_number: i32,

    /// The upload ID of the multipart upload.
    #[serde(skip)]
    #[field(type = "query", rename = "uploadId")]
    pub upload_id: String,

    /// The source bucket and object to copy from.
    /// Format: /SourceBucketName/SourceObjectName
    #[field(type = "header", rename = "x-oss-copy-source")]
    pub copy_source: String,

    /// The range of bytes to copy from the source object.
    /// Format: bytes=first-last
    #[field(type = "header", rename = "x-oss-copy-source-range")]
    pub copy_source_range: Option<String>,

    /// Copy condition: only copy if the source object's ETag matches this value.
    #[field(type = "header", rename = "x-oss-copy-source-if-match")]
    pub copy_source_if_match: Option<String>,

    /// Copy condition: only copy if the source object's ETag does not match this value.
    #[field(type = "header", rename = "x-oss-copy-source-if-none-match")]
    pub copy_source_if_none_match: Option<String>,

    /// Copy condition: only copy if the source object has not been modified since this time.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-copy-source-if-unmodified-since")]
    pub copy_source_if_unmodified_since: Option<DateTime<Utc>>,

    /// Copy condition: only copy if the source object has been modified since this time.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-copy-source-if-modified-since")]
    pub copy_source_if_modified_since: Option<DateTime<Utc>>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    #[serde(skip)]
    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
#[serde(rename = "CopyPartResult")]
pub struct UploadPartCopyResult {
    /// The time when the part was last modified.
    #[serde(rename = "LastModified")]
    pub last_modified: Option<String>, // Using String to avoid deserialization issues

    /// The ETag of the uploaded part.
    #[serde(rename = "ETag")]
    pub etag: Option<String>,

    /// The version ID of the source object that was copied.
    #[field(type = "header", rename = "x-oss-copy-source-version-id")]
    pub copy_source_version_id: Option<String>,

    /// Common result fields
    #[serde(skip)]
    pub common: ResultCommon,
}

// ===== list_parts =====

#[derive(Debug, Default, OssRequestModel)]
pub struct ListPartsRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The upload ID of the multipart upload.
    #[field(type = "query", rename = "uploadId")]
    pub upload_id: String,

    /// The maximum number of parts to return.
    /// Maximum value is 1000, default is 1000.
    #[field(type = "query", rename = "max-parts")]
    pub max_parts: Option<i32>,

    /// The part number marker for specifying the starting position of the list.
    /// Only parts with part numbers greater than this value will be listed.
    #[field(type = "query", rename = "part-number-marker")]
    pub part_number_marker: Option<i32>,

    /// The encoding type for the returned content.
    #[field(type = "query", rename = "encoding-type")]
    pub encoding_type: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
#[serde(rename = "ListPartsResult")]
pub struct ListPartsResult {
    /// The bucket name.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The encoding type of the returned content.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The object key.
    #[serde(rename = "Key")]
    pub key: Option<String>,

    /// The upload ID.
    #[serde(rename = "UploadId")]
    pub upload_id: Option<String>,

    /// The part number marker for the list.
    #[serde(rename = "PartNumberMarker")]
    pub part_number_marker: Option<i32>,

    /// The next part number marker if the results are truncated.
    #[serde(rename = "NextPartNumberMarker")]
    pub next_part_number_marker: Option<i32>,

    /// The maximum number of parts returned.
    #[serde(rename = "MaxParts")]
    pub max_parts: Option<i32>,

    /// Whether the results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The list of parts.
    #[serde(rename = "Part", default)]
    pub parts: Vec<Part>,

    /// Common result fields
    #[serde(skip)]
    pub common: ResultCommon,
}

#[derive(Debug, Default, Deserialize)]
pub struct Part {
    /// The part number.
    #[serde(rename = "PartNumber")]
    pub part_number: i32,

    /// The last modified time of the part.
    #[serde(rename = "LastModified")]
    pub last_modified: Option<String>, // Using String instead of DateTime to avoid deserialization issues

    /// The ETag of the part.
    #[serde(rename = "ETag")]
    pub etag: String,

    /// The size of the part.
    #[serde(rename = "Size")]
    pub size: i64,
}

// ===== complete_multipart_upload =====

#[derive(Debug, Default, Serialize)]
pub struct CompleteMultipartUploadPart {
    /// The part number of the uploaded part.
    #[serde(rename = "PartNumber")]
    pub part_number: i32,

    /// The ETag returned when the part was uploaded.
    // quick-xml already escapes text content; pre-escaping here would
    // double-escape quotes (e.g. `"` -> `&#34;` -> `&amp;#34;`) and the
    // service would reject the part with InvalidPart.
    #[serde(rename = "ETag")]
    pub etag: String,
}

#[derive(Debug, Default, Serialize, OssRequestModel)]
pub struct CompleteMultipartUploadRequest {
    /// The name of the bucket.
    #[serde(skip)]
    pub bucket: String,

    /// The name of the object.
    #[serde(skip)]
    pub key: String,

    /// The upload ID of the multipart upload.
    #[serde(skip)]
    #[field(type = "query", rename = "uploadId")]
    pub upload_id: String,

    /// The encoding type of the object names in the response.
    #[serde(skip)]
    #[field(type = "query", rename = "encoding-type")]
    pub encoding_type: Option<String>,

    /// The size of the data in the HTTP message body. Unit: bytes.
    #[serde(skip)]
    #[field(type = "header", rename = "Content-Length")]
    pub content_length: Option<u64>,

    /// Specify whether to overwrite the target object if it already exists.
    /// Valid values: true and false
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-forbid-overwrite")]
    pub forbid_overwrite: Option<String>,

    /// Specify whether to list all uploaded parts for the current UploadId.
    /// Valid value: yes
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-complete-all")]
    pub complete_all: Option<String>,

    /// The access control list (ACL) of the object.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-object-acl")]
    pub object_acl: Option<String>,

    /// The container that stores information about uploaded parts.
    #[serde(rename = "Part")]
    pub parts: Vec<CompleteMultipartUploadPart>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    #[serde(skip)]
    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
#[serde(rename = "CompleteMultipartUploadResult")]
pub struct CompleteMultipartUploadResult {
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

    /// Version of the object.
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    /// Common result fields
    #[serde(skip)]
    pub common: ResultCommon,
}

// ===== abort_multipart_upload =====

#[derive(Debug, Default, OssRequestModel)]
pub struct AbortMultipartUploadRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The upload ID of the multipart upload to abort.
    #[field(type = "query", rename = "uploadId")]
    pub upload_id: String,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct AbortMultipartUploadResult {
    /// Common result fields
    pub common: ResultCommon,
}

// ===== list_multipart_uploads =====

#[derive(Debug, Default, OssRequestModel)]
pub struct ListMultipartUploadsRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The delimiter for grouping object names.
    #[field(type = "query", rename = "delimiter")]
    pub delimiter: Option<String>,

    /// The maximum number of multipart uploads to return.
    /// Maximum value is 1000, default is 1000.
    #[field(type = "query", rename = "max-uploads")]
    pub max_uploads: Option<i32>,

    /// The key marker for specifying the starting position of the result.
    #[field(type = "query", rename = "key-marker")]
    pub key_marker: Option<String>,

    /// The prefix to limit the returned object keys.
    #[field(type = "query", rename = "prefix")]
    pub prefix: Option<String>,

    /// The upload ID marker for specifying the starting position of the result.
    #[field(type = "query", rename = "upload-id-marker")]
    pub upload_id_marker: Option<String>,

    /// The encoding type for the returned content.
    #[field(type = "query", rename = "encoding-type")]
    pub encoding_type: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, Deserialize, OssResultModel)]
#[serde(rename = "ListMultipartUploadsResult")]
pub struct ListMultipartUploadsResult {
    /// The bucket name.
    #[serde(rename = "Bucket")]
    pub bucket: Option<String>,

    /// The encoding type of the returned content.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The starting object key position of the list.
    #[serde(rename = "KeyMarker")]
    pub key_marker: Option<String>,

    /// The starting upload ID position of the list.
    #[serde(rename = "UploadIdMarker")]
    pub upload_id_marker: Option<String>,

    /// The next key marker if the results are truncated.
    #[serde(rename = "NextKeyMarker")]
    pub next_key_marker: Option<String>,

    /// The next upload ID marker if the results are truncated.
    #[serde(rename = "NextUploadMarker")]
    pub next_upload_marker: Option<String>,

    /// The maximum number of uploads returned.
    #[serde(rename = "MaxUploads")]
    pub max_uploads: Option<i32>,

    /// Whether the results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The delimiter used for grouping object names.
    #[serde(rename = "Delimiter")]
    pub delimiter: Option<String>,

    /// The prefix used to limit object keys.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// The list of multipart uploads.
    #[serde(rename = "Upload", default)]
    pub uploads: Vec<MultipartUpload>,

    /// Common result fields
    #[serde(skip)]
    pub common: ResultCommon,
}

#[derive(Debug, Default, Deserialize)]
pub struct MultipartUpload {
    /// The object key of the multipart upload.
    #[serde(rename = "Key")]
    pub key: String,

    /// The upload ID of the multipart upload.
    #[serde(rename = "UploadId")]
    pub upload_id: String,

    /// The time when the multipart upload was initiated.
    #[serde(rename = "Initiated")]
    pub initiated: Option<String>, // Changed from DateTime<Utc> to String for now
}
