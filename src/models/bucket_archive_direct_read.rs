//! Bucket archive direct read operations: the real-time access setting of Archive objects.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared archive direct read shape =====

/// The container that stores the configurations for real-time access of Archive objects,
/// serialized as the `<ArchiveDirectReadConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ArchiveDirectReadConfiguration {
    /// Specifies whether to enable real-time access of Archive objects for the bucket. Valid
    /// values are `true` and `false`.
    #[serde(rename = "Enabled", skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

// ===== put_bucket_archive_direct_read =====

/// Request for
/// [`Client::put_bucket_archive_direct_read`](crate::client::Client::put_bucket_archive_direct_read).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketArchiveDirectReadRequest { archive_direct_read_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketArchiveDirectReadRequest;
///
/// let request = PutBucketArchiveDirectReadRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketArchiveDirectReadRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The request body schema, which the operation requires.
    pub archive_direct_read_configuration: Option<ArchiveDirectReadConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketArchiveDirectReadRequest {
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

impl PutBucketArchiveDirectReadRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_archive_direct_read_configuration(
        mut self,
        archive_direct_read_configuration: ArchiveDirectReadConfiguration,
    ) -> Self {
        self.archive_direct_read_configuration = Some(archive_direct_read_configuration);
        self
    }
}

/// The result for the PutBucketArchiveDirectRead operation.
#[derive(Debug, Default)]
pub struct PutBucketArchiveDirectReadResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketArchiveDirectReadResult {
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

// ===== get_bucket_archive_direct_read =====

/// Request for
/// [`Client::get_bucket_archive_direct_read`](crate::client::Client::get_bucket_archive_direct_read).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketArchiveDirectReadRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketArchiveDirectReadRequest;
///
/// let request = GetBucketArchiveDirectReadRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketArchiveDirectReadRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketArchiveDirectReadRequest {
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

impl GetBucketArchiveDirectReadRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketArchiveDirectRead operation.
#[derive(Debug, Default)]
pub struct GetBucketArchiveDirectReadResult {
    /// The container that stores the configurations for real-time access of Archive objects.
    pub archive_direct_read_configuration: Option<ArchiveDirectReadConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketArchiveDirectReadResult {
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
