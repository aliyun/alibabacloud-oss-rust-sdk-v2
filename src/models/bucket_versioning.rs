//! Bucket versioning operations: enable or suspend versioning, read the current
//! state, and list the object versions and delete markers of a bucket.

use super::RequestCommon;
use crate::Headers;
use crate::models::{CommonPrefix, Owner};
use crate::utils::option_time_rfc3339_serde;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared versioning shapes =====

/// The container that stores the versioning state of a bucket, serialized as the
/// `<VersioningConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct VersioningConfiguration {
    /// The versioning state of the bucket. Valid values:
    /// - `Enabled`: enables versioning. The bucket stores every object version.
    /// - `Suspended`: suspends versioning. New objects get the version ID `null`,
    ///   while the existing versions are retained.
    #[serde(rename = "Status", skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// The metadata of a returned object version, serialized as the `<Version>` XML
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ObjectVersion {
    /// The name of the object.
    #[serde(rename = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// The version ID of the object. The value is `null` for an object that was
    /// uploaded while versioning was suspended or disabled.
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,

    /// Indicates whether the version is the current version.
    #[serde(rename = "IsLatest", skip_serializing_if = "Option::is_none")]
    pub is_latest: Option<bool>,

    /// The time when the object version was created.
    #[serde(
        rename = "LastModified",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified: Option<DateTime<Utc>>,

    /// The entity tag (ETag) of the object version.
    #[serde(rename = "ETag", skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,

    /// The size of the object version. Unit: bytes.
    #[serde(rename = "Size", skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,

    /// The storage class of the object version.
    #[serde(rename = "StorageClass", skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner", skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,

    /// The restoration status of the object version.
    #[serde(rename = "RestoreInfo", skip_serializing_if = "Option::is_none")]
    pub restore_info: Option<String>,
}

/// The metadata of a delete marker, serialized as the `<DeleteMarker>` XML
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DeleteMarkerEntry {
    /// The name of the object the delete marker belongs to.
    #[serde(rename = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// The version ID of the delete marker.
    #[serde(rename = "VersionId", skip_serializing_if = "Option::is_none")]
    pub version_id: Option<String>,

    /// Indicates whether the delete marker is the current version of the object.
    #[serde(rename = "IsLatest", skip_serializing_if = "Option::is_none")]
    pub is_latest: Option<bool>,

    /// The time when the delete marker was created.
    #[serde(
        rename = "LastModified",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_modified: Option<DateTime<Utc>>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner", skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,
}

// ===== put_bucket_versioning =====

/// Request for [`Client::put_bucket_versioning`](crate::client::Client::put_bucket_versioning).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketVersioningRequest;
///
/// let request = PutBucketVersioningRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketVersioningRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The versioning state to configure on the bucket. Only `Enabled` and
    /// `Suspended` are accepted.
    pub versioning_configuration: Option<VersioningConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketVersioningRequest {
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

impl PutBucketVersioningRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_versioning_configuration(
        mut self,
        versioning_configuration: VersioningConfiguration,
    ) -> Self {
        self.versioning_configuration = Some(versioning_configuration);
        self
    }
}

/// The result for the PutBucketVersioning operation.
#[derive(Debug, Default)]
pub struct PutBucketVersioningResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutBucketVersioningResult {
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

// ===== get_bucket_versioning =====

/// Request for [`Client::get_bucket_versioning`](crate::client::Client::get_bucket_versioning).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketVersioningRequest;
///
/// let request = GetBucketVersioningRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketVersioningRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketVersioningRequest {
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

impl GetBucketVersioningRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketVersioning operation.
///
/// The XML body is the complete [`VersioningConfiguration`] container. A bucket
/// on which versioning was never configured reports no container at all.
#[derive(Debug, Default)]
pub struct GetBucketVersioningResult {
    /// The container that stores the versioning state of the bucket. `None` when
    /// the response carries no body.
    pub versioning_configuration: Option<VersioningConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketVersioningResult {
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

    /// The versioning state of the bucket: `Enabled`, `Suspended`, or `""` when
    /// versioning was never configured.
    ///
    /// Convenience shortcut for `versioning_configuration.status`; read the
    /// struct member directly when the full container is needed.
    #[inline]
    pub fn versioning_status(&self) -> &str {
        self.versioning_configuration
            .as_ref()
            .and_then(|config| config.status.as_deref())
            .unwrap_or("")
    }
}

// ===== list_object_versions =====

/// Request for [`Client::list_object_versions`](crate::client::Client::list_object_versions).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ListObjectVersionsRequest;
///
/// let request = ListObjectVersionsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct ListObjectVersionsRequest {
    /// The name of the bucket containing the objects.
    pub bucket: Option<String>,
    /// The character that is used to group objects by name. If you specify the
    /// delimiter parameter in the request, the response contains the
    /// CommonPrefixes parameter. The objects whose names contain the same
    /// string from the prefix to the next occurrence of the delimiter are
    /// grouped as a single result element in CommonPrefixes.
    pub delimiter: Option<String>,
    /// The name of the object from which the list operation starts. You must
    /// also specify the version of the object in version-id-marker. The
    /// objects are listed in alphabetical order of their names, starting from
    /// the version that follows the specified key and version pair.
    pub key_marker: Option<String>,
    /// The version ID of the object specified in key_marker from which the list
    /// operation starts. If it is left empty together with key_marker, all
    /// versions of all objects are listed. If it is left empty while key_marker
    /// is specified, all versions of the specified object are listed.
    pub version_id_marker: Option<String>,
    /// The maximum number of objects that you want to return. If the list
    /// operation cannot be complete at a time because the max-keys parameter
    /// is specified, the NextKeyMarker and NextVersionIdMarker elements are
    /// included in the response as the markers of the next list operation.
    pub max_keys: Option<i32>,
    /// The prefix that the names of the returned objects must contain.
    pub prefix: Option<String>,
    /// The encoding type of the content in the response. Valid value: url. The
    /// SDK requests url encoding and hands the values back decoded.
    pub encoding_type: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListObjectVersionsRequest {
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

impl ListObjectVersionsRequest {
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
    pub fn with_key_marker(mut self, key_marker: impl Into<String>) -> Self {
        self.key_marker = Some(key_marker.into());
        self
    }

    #[inline]
    pub fn with_version_id_marker(mut self, version_id_marker: impl Into<String>) -> Self {
        self.version_id_marker = Some(version_id_marker.into());
        self
    }

    #[inline]
    pub fn with_max_keys(mut self, max_keys: i32) -> Self {
        self.max_keys = Some(max_keys);
        self
    }

    #[inline]
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }
}

/// The XML wire-format body of the ListObjectVersions (GetBucketVersions)
/// response.
///
/// Used only by the transform layer for deserialization; read the parsed values
/// through [`ListObjectVersionsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct ListVersionsResultXml {
    /// The name of the bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The prefix contained in the returned object names.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// The object from which the list operation starts.
    #[serde(rename = "KeyMarker")]
    pub key_marker: Option<String>,

    /// The version from which the list operation starts.
    #[serde(rename = "VersionIdMarker")]
    pub version_id_marker: Option<String>,

    /// If not all results are returned, the NextKeyMarker of the next request.
    #[serde(rename = "NextKeyMarker")]
    pub next_key_marker: Option<String>,

    /// If not all results are returned, the NextVersionIdMarker of the next
    /// request.
    #[serde(rename = "NextVersionIdMarker")]
    pub next_version_id_marker: Option<String>,

    /// The maximum number of returned objects in the response.
    #[serde(rename = "MaxKeys")]
    pub max_keys: Option<i32>,

    /// The character that is used to group objects by name.
    #[serde(rename = "Delimiter")]
    pub delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The encoding type of the content in the response.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The container that stores the versions of objects except delete markers.
    #[serde(rename = "Version", default)]
    pub versions: Vec<ObjectVersion>,

    /// The container that stores delete markers.
    #[serde(rename = "DeleteMarker", default)]
    pub delete_markers: Vec<DeleteMarkerEntry>,

    /// If the Delimiter parameter is specified, the CommonPrefixes elements.
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,
}

/// The result for the ListObjectVersions (GetBucketVersions) operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListObjectVersionsResult {
    /// The name of the bucket.
    pub(crate) name: Option<String>,

    /// The prefix contained in the returned object names.
    pub(crate) prefix: Option<String>,

    /// The object from which the list operation starts.
    pub(crate) key_marker: Option<String>,

    /// The version from which the list operation starts.
    pub(crate) version_id_marker: Option<String>,

    /// If not all results are returned, the NextKeyMarker of the next request.
    pub(crate) next_key_marker: Option<String>,

    /// If not all results are returned, the NextVersionIdMarker of the next
    /// request.
    pub(crate) next_version_id_marker: Option<String>,

    /// The maximum number of returned objects in the response.
    pub(crate) max_keys: Option<i32>,

    /// The character that is used to group objects by name.
    pub(crate) delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    /// The encoding type of the content in the response.
    pub(crate) encoding_type: Option<String>,

    /// The container that stores the versions of objects except delete markers.
    pub(crate) versions: Vec<ObjectVersion>,

    /// The container that stores delete markers.
    pub(crate) delete_markers: Vec<DeleteMarkerEntry>,

    /// If the Delimiter parameter is specified, the CommonPrefixes elements.
    pub(crate) common_prefixes: Vec<CommonPrefix>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListObjectVersionsResult {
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

    /// The name of the bucket, or `""` when the server did not return one.
    #[inline]
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }

    /// The prefix contained in the returned object names, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or("")
    }

    /// The object from which the list operation starts, or `""` when the server
    /// did not return one.
    #[inline]
    pub fn key_marker(&self) -> &str {
        self.key_marker.as_deref().unwrap_or("")
    }

    /// The version from which the list operation starts, or `""` when the server
    /// did not return one.
    #[inline]
    pub fn version_id_marker(&self) -> &str {
        self.version_id_marker.as_deref().unwrap_or("")
    }

    /// The NextKeyMarker of the following request when the results are
    /// truncated, or `""` when the server did not return one.
    #[inline]
    pub fn next_key_marker(&self) -> &str {
        self.next_key_marker.as_deref().unwrap_or("")
    }

    /// The NextVersionIdMarker of the following request when the results are
    /// truncated, or `""` when the server did not return one.
    #[inline]
    pub fn next_version_id_marker(&self) -> &str {
        self.next_version_id_marker.as_deref().unwrap_or("")
    }

    /// The maximum number of returned objects in the response, or `-1` when the
    /// server did not return one.
    #[inline]
    pub fn max_keys(&self) -> i32 {
        self.max_keys.unwrap_or(-1)
    }

    /// The character used to group objects by name, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn delimiter(&self) -> &str {
        self.delimiter.as_deref().unwrap_or("")
    }

    /// Whether the returned results are truncated, or `false` when the server
    /// did not return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The encoding type of the content in the response, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }

    /// The container that stores the versions of objects except delete markers.
    #[inline]
    pub fn versions(&self) -> &Vec<ObjectVersion> {
        &self.versions
    }

    /// The container that stores delete markers.
    #[inline]
    pub fn delete_markers(&self) -> &Vec<DeleteMarkerEntry> {
        &self.delete_markers
    }

    /// Objects whose names contain the same string that ranges from the prefix
    /// to the next occurrence of the delimiter.
    #[inline]
    pub fn common_prefixes(&self) -> &Vec<CommonPrefix> {
        &self.common_prefixes
    }
}
