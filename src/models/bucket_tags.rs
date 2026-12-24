//! Bucket tags operations: the tags a bucket carries.
//!
//! The `<Tagging>` container is shared with the object tagging operations, so the
//! bucket side reuses [`Tagging`], [`TagSet`] and [`Tag`] from there.

use super::{RequestCommon, Tag, TagSet, Tagging};
use crate::Headers;
use serde::Deserialize;
use std::collections::HashMap;

// ===== put_bucket_tags =====

/// Request for
/// [`Client::put_bucket_tags`](crate::client::Client::put_bucket_tags).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketTagsRequest { tagging, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketTagsRequest;
///
/// let request = PutBucketTagsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketTagsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The tags to configure. The set replaces every tag the bucket already has.
    /// You can configure up to 20 tags in each request.
    pub tagging: Option<Tagging>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketTagsRequest {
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

impl PutBucketTagsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_tagging(mut self, tagging: Tagging) -> Self {
        self.tagging = Some(tagging);
        self
    }
}

/// The result for the PutBucketTags operation.
#[derive(Debug, Default)]
pub struct PutBucketTagsResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketTagsResult {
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

// ===== get_bucket_tags =====

/// Request for
/// [`Client::get_bucket_tags`](crate::client::Client::get_bucket_tags).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketTagsRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketTagsRequest;
///
/// let request = GetBucketTagsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketTagsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketTagsRequest {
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

impl GetBucketTagsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The XML wire-format body of the GetBucketTags response.
///
/// Used only by the transform layer for deserialization; read the parsed values
/// through [`GetBucketTagsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct GetBucketTagsResultXml {
    /// The container that stores the collection of tags.
    #[serde(rename = "TagSet", default)]
    pub tag_set: Option<TagSet>,
}

/// The result for the GetBucketTags operation.
#[derive(Debug, Default)]
pub struct GetBucketTagsResult {
    /// The tags the bucket carries.
    pub(crate) tags: Vec<Tag>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketTagsResult {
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

    /// The tags the bucket carries, in the order the service returned them.
    #[inline]
    pub fn tags(&self) -> &Vec<Tag> {
        &self.tags
    }
}

// ===== delete_bucket_tags =====

/// Request for
/// [`Client::delete_bucket_tags`](crate::client::Client::delete_bucket_tags).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteBucketTagsRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteBucketTagsRequest;
///
/// let request = DeleteBucketTagsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteBucketTagsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketTagsRequest {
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

impl DeleteBucketTagsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteBucketTags operation.
#[derive(Debug, Default)]
pub struct DeleteBucketTagsResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteBucketTagsResult {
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
