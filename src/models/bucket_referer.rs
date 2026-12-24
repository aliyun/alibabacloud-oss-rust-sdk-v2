//! Bucket referer operations: hotlink protection configuration.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared referer shapes =====

/// The container that stores the Referer whitelist, serialized as the
/// `<RefererList>` XML element.
///
/// The PutBucketReferer operation overwrites the existing whitelist with this
/// one. Omitting the container clears it.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RefererList {
    /// The addresses in the Referer whitelist.
    #[serde(rename = "Referer", default)]
    pub referers: Vec<String>,
}

/// The container that stores the Referer blacklist, serialized as the
/// `<RefererBlacklist>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RefererBlacklist {
    /// The addresses in the Referer blacklist.
    #[serde(rename = "Referer", default)]
    pub referers: Vec<String>,
}

/// The container that stores the hotlink protection configurations, serialized
/// as the `<RefererConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RefererConfiguration {
    /// Specifies whether to allow a request whose Referer field is empty. Valid
    /// values:
    /// - `true` (default)
    /// - `false`
    #[serde(rename = "AllowEmptyReferer", skip_serializing_if = "Option::is_none")]
    pub allow_empty_referer: Option<bool>,

    /// Specifies whether to truncate the query string in the URL when the
    /// Referer is matched. Valid values:
    /// - `true` (default)
    /// - `false`
    #[serde(
        rename = "AllowTruncateQueryString",
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_truncate_query_string: Option<bool>,

    /// Specifies whether to truncate the path and parts that follow the path in
    /// the URL when the Referer is matched. Valid values:
    /// - `true`
    /// - `false`
    #[serde(rename = "TruncatePath", skip_serializing_if = "Option::is_none")]
    pub truncate_path: Option<bool>,

    /// The container that stores the Referer whitelist.
    #[serde(rename = "RefererList", skip_serializing_if = "Option::is_none")]
    pub referer_list: Option<RefererList>,

    /// The container that stores the Referer blacklist.
    #[serde(rename = "RefererBlacklist", skip_serializing_if = "Option::is_none")]
    pub referer_blacklist: Option<RefererBlacklist>,
}

// ===== put_bucket_referer =====

/// Request for [`Client::put_bucket_referer`](crate::client::Client::put_bucket_referer).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketRefererRequest { referer_configuration, ..Default::default() }`) or
/// assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketRefererRequest;
///
/// let request = PutBucketRefererRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketRefererRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The hotlink protection configuration to apply.
    pub referer_configuration: Option<RefererConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketRefererRequest {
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

impl PutBucketRefererRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_referer_configuration(
        mut self,
        referer_configuration: RefererConfiguration,
    ) -> Self {
        self.referer_configuration = Some(referer_configuration);
        self
    }
}

/// The result for the PutBucketReferer operation.
#[derive(Debug, Default)]
pub struct PutBucketRefererResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketRefererResult {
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

// ===== get_bucket_referer =====

/// Request for [`Client::get_bucket_referer`](crate::client::Client::get_bucket_referer).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketRefererRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketRefererRequest;
///
/// let request = GetBucketRefererRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketRefererRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketRefererRequest {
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

impl GetBucketRefererRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketReferer operation.
#[derive(Debug, Default)]
pub struct GetBucketRefererResult {
    /// The hotlink protection configuration of the bucket. `None` when the
    /// response carries no body.
    pub referer_configuration: Option<RefererConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketRefererResult {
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
