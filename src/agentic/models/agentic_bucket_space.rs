//! Bucket space operations: the listing of the bucket spaces of an agentic
//! bucket.

use crate::Headers;
use crate::models::Owner;
use crate::models::RequestCommon;
use serde::Deserialize;
use std::collections::HashMap;

// ===== list_bucket_spaces =====

/// The summary of one bucket space in a ListBucketSpaces listing, serialized as
/// the `<BucketSpace>` XML element.
#[derive(Debug, Default, Deserialize)]
pub struct BucketSpaceSummary {
    /// The name of the bucket space.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The region in which the bucket space is located.
    #[serde(rename = "Location")]
    pub location: Option<String>,

    /// The time when the bucket space was created, read back as the string the
    /// service returned.
    #[serde(rename = "CreationDate")]
    pub creation_date: Option<String>,

    /// The storage class of the bucket space.
    #[serde(rename = "StorageClass")]
    pub storage_class: Option<String>,
}

/// Deserializes the `<BucketSpaces>` container, which holds the repeated
/// `<BucketSpace>` items of a listing.
mod bucket_spaces_de {
    use serde::{Deserialize, Deserializer};

    use super::BucketSpaceSummary;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<BucketSpaceSummary>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Wrapper {
            #[serde(rename = "BucketSpace", default)]
            bucket_spaces: Vec<BucketSpaceSummary>,
        }

        Wrapper::deserialize(deserializer).map(|w| w.bucket_spaces)
    }
}

/// Request for the ListBucketSpaces operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`ListBucketSpacesRequest { prefix, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::ListBucketSpacesRequest;
///
/// let request = ListBucketSpacesRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct ListBucketSpacesRequest {
    /// The short name of the agentic bucket whose bucket spaces are listed.
    pub bucket: Option<String>,
    /// The prefix that the names of the returned bucket spaces must contain.
    pub prefix: Option<String>,
    /// The token from which the list operation starts. Use the
    /// `next_continuation_token` of the previous response.
    pub continuation_token: Option<String>,
    /// The name of the bucket space after which the list operation begins, sorted
    /// alphabetically.
    pub start_after: Option<String>,
    /// The maximum number of bucket spaces that can be returned.
    pub max_keys: Option<i32>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListBucketSpacesRequest {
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

impl ListBucketSpacesRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    #[inline]
    pub fn with_continuation_token(mut self, continuation_token: impl Into<String>) -> Self {
        self.continuation_token = Some(continuation_token.into());
        self
    }

    #[inline]
    pub fn with_start_after(mut self, start_after: impl Into<String>) -> Self {
        self.start_after = Some(start_after.into());
        self
    }

    #[inline]
    pub fn with_max_keys(mut self, max_keys: i32) -> Self {
        self.max_keys = Some(max_keys);
        self
    }
}

/// The XML wire-format body of the ListBucketSpaces response.
///
/// Used only by the transform layer for deserialization; read the parsed values
/// through [`ListBucketSpacesResult`].
#[derive(Debug, Default, Deserialize)]
#[serde(rename = "ListBucketSpacesResult")]
pub struct ListBucketSpacesResultXml {
    /// The container that stores information about the bucket space owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    /// The container that stores the listed bucket spaces.
    #[serde(rename = "BucketSpaces", default, with = "bucket_spaces_de")]
    pub bucket_spaces: Vec<BucketSpaceSummary>,

    /// The prefix that the names of the returned bucket spaces contain.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// The maximum number of bucket spaces that can be returned.
    #[serde(rename = "MaxKeys")]
    pub max_keys: Option<i32>,

    /// The token from which the list operation started.
    #[serde(rename = "ContinuationToken")]
    pub continuation_token: Option<String>,

    /// The token from which the next list operation starts.
    #[serde(rename = "NextContinuationToken")]
    pub next_continuation_token: Option<String>,

    /// The name of the bucket space after which the list operation began.
    #[serde(rename = "StartAfter")]
    pub start_after: Option<String>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,
}

/// The result for the ListBucketSpaces operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListBucketSpacesResult {
    /// The container that stores information about the bucket space owner.
    pub(crate) owner: Option<Owner>,

    /// The bucket spaces in the agentic bucket.
    pub(crate) bucket_spaces: Vec<BucketSpaceSummary>,

    /// The prefix that the names of the returned bucket spaces contain.
    pub(crate) prefix: Option<String>,

    /// The maximum number of bucket spaces that can be returned.
    pub(crate) max_keys: Option<i32>,

    /// The token from which the list operation started.
    pub(crate) continuation_token: Option<String>,

    /// The token from which the next list operation starts.
    pub(crate) next_continuation_token: Option<String>,

    /// The name of the bucket space after which the list operation began.
    pub(crate) start_after: Option<String>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListBucketSpacesResult {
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

    /// The container that stores information about the bucket space owner, or
    /// `None` when the server did not return one.
    #[inline]
    pub fn owner(&self) -> Option<&Owner> {
        self.owner.as_ref()
    }

    /// The bucket spaces in the agentic bucket.
    #[inline]
    pub fn bucket_spaces(&self) -> &Vec<BucketSpaceSummary> {
        &self.bucket_spaces
    }

    /// The prefix that the names of the returned bucket spaces contain, or `""`
    /// when the server did not return one.
    #[inline]
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or("")
    }

    /// The maximum number of bucket spaces that can be returned, or `-1` when the
    /// server did not return one.
    #[inline]
    pub fn max_keys(&self) -> i32 {
        self.max_keys.unwrap_or(-1)
    }

    /// The token from which the list operation started, or `""` when the server
    /// did not return one.
    #[inline]
    pub fn continuation_token(&self) -> &str {
        self.continuation_token.as_deref().unwrap_or("")
    }

    /// The token from which the next list operation starts, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn next_continuation_token(&self) -> &str {
        self.next_continuation_token.as_deref().unwrap_or("")
    }

    /// The name of the bucket space after which the list operation began, or `""`
    /// when the server did not return one.
    #[inline]
    pub fn start_after(&self) -> &str {
        self.start_after.as_deref().unwrap_or("")
    }

    /// Whether the returned results are truncated, or `false` when the server did
    /// not return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }
}
