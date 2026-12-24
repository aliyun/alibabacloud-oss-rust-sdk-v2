//! Service-level operations: list buckets.

use super::RequestCommon;
use crate::Headers;
use crate::models::{BucketProperties, Owner};
use crate::utils::bucket_properties_de;
use serde::Deserialize;
use std::collections::HashMap;

// ===== list_buckets =====

/// Request for [`Client::list_buckets`](crate::client::Client::list_buckets).
///
/// Typed property fields are `pub`: construct it literally
/// (`ListBucketsRequest { prefix, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ListBucketsRequest;
///
/// let request = ListBucketsRequest::default()
///     .with_max_keys(100);
/// ```
#[derive(Default)]
pub struct ListBucketsRequest {
    /// The ID of the resource group.
    pub resource_group_id: Option<String>,
    /// The name of the bucket from which the list operation begins.
    pub marker: Option<String>,
    /// The maximum number of buckets that can be returned in the single query.
    /// Valid values: 1 to 1000.
    pub max_keys: Option<i32>,
    /// The prefix that the names of returned buckets must contain.
    /// Limits the response to keys that begin with the specified prefix.
    pub prefix: Option<String>,
    /// The encoding type of the content in the response. Valid value: url.
    /// The SDK does not request an encoding by default, and it decodes nothing:
    /// bucket names are [a-z0-9-], so only a caller-supplied encoding would make
    /// the echoed `prefix` arrive escaped.
    pub encoding_type: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListBucketsRequest {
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

impl ListBucketsRequest {
    #[inline]
    pub fn with_resource_group_id(mut self, resource_group_id: impl Into<String>) -> Self {
        self.resource_group_id = Some(resource_group_id.into());
        self
    }

    #[inline]
    pub fn with_marker(mut self, marker: impl Into<String>) -> Self {
        self.marker = Some(marker.into());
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

/// The XML wire-format body of the ListBuckets response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`ListBucketsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct ListBucketsResultXml {
    /// The prefix contained in the names of the returned bucket.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// The name of the bucket after which the ListBuckets operation starts.
    #[serde(rename = "Marker")]
    pub marker: Option<String>,

    /// The maximum number of buckets that can be returned for the request.
    #[serde(rename = "MaxKeys")]
    pub max_keys: Option<i32>,

    /// Indicates whether all results are returned.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The marker for the next ListBuckets request.
    #[serde(rename = "NextMarker")]
    pub next_marker: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    /// The container that stores information about buckets.
    #[serde(rename = "Buckets", with = "bucket_properties_de")]
    pub buckets: Vec<BucketProperties>,
}

/// The result for the ListBuckets operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListBucketsResult {
    /// The prefix contained in the names of the returned bucket.
    pub(crate) prefix: Option<String>,

    /// The name of the bucket after which the ListBuckets operation starts.
    pub(crate) marker: Option<String>,

    /// The maximum number of buckets that can be returned for the request.
    pub(crate) max_keys: Option<i32>,

    /// Indicates whether all results are returned.
    pub(crate) is_truncated: Option<bool>,

    /// The marker for the next ListBuckets request.
    pub(crate) next_marker: Option<String>,

    /// The container that stores information about the bucket owner.
    pub(crate) owner: Option<Owner>,

    /// The container that stores information about buckets.
    pub(crate) buckets: Vec<BucketProperties>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListBucketsResult {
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

    /// The prefix contained in the names of the returned bucket, or `""` when
    /// the server did not return one.
    #[inline]
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or("")
    }

    /// The name of the bucket after which the ListBuckets operation starts, or
    /// `""` when the server did not return one.
    #[inline]
    pub fn marker(&self) -> &str {
        self.marker.as_deref().unwrap_or("")
    }

    /// The maximum number of buckets that can be returned for the request, or
    /// `-1` when the server did not return one.
    #[inline]
    pub fn max_keys(&self) -> i32 {
        self.max_keys.unwrap_or(-1)
    }

    /// Whether all results are returned, or `false` when the server did not
    /// return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The marker for the next ListBuckets request, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn next_marker(&self) -> &str {
        self.next_marker.as_deref().unwrap_or("")
    }

    /// The container that stores information about the bucket owner, or `None`
    /// when the server did not return one.
    #[inline]
    pub fn owner(&self) -> Option<&Owner> {
        self.owner.as_ref()
    }

    /// The container that stores information about buckets.
    #[inline]
    pub fn buckets(&self) -> &Vec<BucketProperties> {
        &self.buckets
    }
}
