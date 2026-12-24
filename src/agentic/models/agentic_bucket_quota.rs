//! Agentic bucket quota operations: the default storage quota of the bucket
//! spaces of an agentic bucket.

use crate::Headers;
use crate::models::RequestCommon;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== put_agentic_bucket_storage_quota =====

/// The container that stores the default storage quota of the bucket spaces of an
/// agentic bucket, serialized as the `<QuotaConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct QuotaConfiguration {
    /// The maximum storage capacity of a new bucket space, in bytes.
    #[serde(rename = "StorageQuota", skip_serializing_if = "Option::is_none")]
    pub storage_quota: Option<i64>,

    /// The enforcement mode of the storage quota. Valid values: `Strict`, which
    /// rejects a write that exceeds the quota, and `Warning`, which allows it and
    /// reports a warning.
    #[serde(rename = "Mode", skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,

    /// The most recently calculated storage usage, in bytes. It is reported by the
    /// service and skipped when serializing.
    #[serde(rename = "CurrentUsage", skip_serializing_if = "Option::is_none")]
    pub current_usage: Option<i64>,
}

/// Request for the PutAgenticBucketStorageQuota operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutAgenticBucketStorageQuotaRequest { quota_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::PutAgenticBucketStorageQuotaRequest;
///
/// let request = PutAgenticBucketStorageQuotaRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutAgenticBucketStorageQuotaRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// The default storage quota configuration for new bucket spaces.
    pub quota_configuration: Option<QuotaConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutAgenticBucketStorageQuotaRequest {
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

impl PutAgenticBucketStorageQuotaRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_quota_configuration(mut self, quota_configuration: QuotaConfiguration) -> Self {
        self.quota_configuration = Some(quota_configuration);
        self
    }
}

/// The result for the PutAgenticBucketStorageQuota operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct PutAgenticBucketStorageQuotaResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutAgenticBucketStorageQuotaResult {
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

// ===== get_agentic_bucket_storage_quota =====

/// Request for the GetAgenticBucketStorageQuota operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetAgenticBucketStorageQuotaRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::GetAgenticBucketStorageQuotaRequest;
///
/// let request = GetAgenticBucketStorageQuotaRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetAgenticBucketStorageQuotaRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetAgenticBucketStorageQuotaRequest {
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

impl GetAgenticBucketStorageQuotaRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetAgenticBucketStorageQuota operation.
#[derive(Debug, Default)]
pub struct GetAgenticBucketStorageQuotaResult {
    /// The default storage quota configuration for new bucket spaces.
    /// `None` when the response carries no body.
    pub quota_configuration: Option<QuotaConfiguration>,
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetAgenticBucketStorageQuotaResult {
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

// ===== delete_agentic_bucket_storage_quota =====

/// Request for the DeleteAgenticBucketStorageQuota operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteAgenticBucketStorageQuotaRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::DeleteAgenticBucketStorageQuotaRequest;
///
/// let request = DeleteAgenticBucketStorageQuotaRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteAgenticBucketStorageQuotaRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteAgenticBucketStorageQuotaRequest {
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

impl DeleteAgenticBucketStorageQuotaRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteAgenticBucketStorageQuota operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct DeleteAgenticBucketStorageQuotaResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteAgenticBucketStorageQuotaResult {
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
