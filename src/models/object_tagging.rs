//! Object tagging operations.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared tagging shapes =====

/// The `<Tagging>` container that stores the tags.
///
/// Used as the PutObjectTagging request body and mirrored by the GetObjectTagging
/// response.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Tagging {
    /// The container used to store a set of tags.
    #[serde(rename = "TagSet", skip_serializing_if = "Option::is_none")]
    pub tag_set: Option<TagSet>,
}

/// The `<TagSet>` container for tags.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TagSet {
    /// The tags.
    #[serde(rename = "Tag", default)]
    pub tags: Vec<Tag>,
}

/// A single `<Tag>` key-value pair.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Tag {
    /// The key of a tag.
    /// A tag key can be up to 64 bytes in length. A tag key cannot start with
    /// `http://`, `https://`, or `Aliyun`. A tag key must be UTF-8 encoded and
    /// cannot be left empty.
    #[serde(rename = "Key", skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,

    /// The value of the tag that you want to add or modify.
    /// A tag value can be up to 128 bytes in length. A tag value must be UTF-8
    /// encoded. The tag value can be left empty.
    #[serde(rename = "Value", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

// ===== put_object_tagging =====

/// Request for [`Client::put_object_tagging`](crate::client::Client::put_object_tagging).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutObjectTaggingRequest;
///
/// let request = PutObjectTaggingRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct PutObjectTaggingRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the target object.
    pub version_id: Option<String>,
    /// The container that stores the tags to configure. It replaces every tag the
    /// object already has, so an empty tag set clears them.
    pub tagging: Option<Tagging>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutObjectTaggingRequest {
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

impl PutObjectTaggingRequest {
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
    pub fn with_tagging(mut self, tagging: Tagging) -> Self {
        self.tagging = Some(tagging);
        self
    }
}

/// The result for the PutObjectTagging operation.
#[derive(Debug, Default)]
pub struct PutObjectTaggingResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutObjectTaggingResult {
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
}

// ===== get_object_tagging =====

/// Request for [`Client::get_object_tagging`](crate::client::Client::get_object_tagging).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetObjectTaggingRequest;
///
/// let request = GetObjectTaggingRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct GetObjectTaggingRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the object that you want to query.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetObjectTaggingRequest {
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

impl GetObjectTaggingRequest {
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

/// The XML wire-format body of the GetObjectTagging response.
///
/// Used only by the transform layer for deserialization; read the parsed values
/// through [`GetObjectTaggingResult`].
#[derive(Debug, Default, Deserialize)]
pub struct GetObjectTaggingResultXml {
    /// The container that stores the collection of tags.
    #[serde(rename = "TagSet", default)]
    pub tag_set: Option<TagSet>,
}

/// The result for the GetObjectTagging operation.
#[derive(Debug, Default)]
pub struct GetObjectTaggingResult {
    /// The tags the object carries.
    pub(crate) tags: Vec<Tag>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetObjectTaggingResult {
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

    /// The tags the object carries, in the order the service returned them.
    #[inline]
    pub fn tags(&self) -> &Vec<Tag> {
        &self.tags
    }
}

// ===== delete_object_tagging =====

/// Request for [`Client::delete_object_tagging`](crate::client::Client::delete_object_tagging).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteObjectTaggingRequest;
///
/// let request = DeleteObjectTaggingRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct DeleteObjectTaggingRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the object that you want to delete.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteObjectTaggingRequest {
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

impl DeleteObjectTaggingRequest {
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

/// The result for the DeleteObjectTagging operation.
#[derive(Debug, Default)]
pub struct DeleteObjectTaggingResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl DeleteObjectTaggingResult {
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
}
