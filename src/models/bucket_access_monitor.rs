//! Bucket access monitor operations: the access tracking setting of a bucket.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared access monitor shape =====

/// The container that stores the access tracking status of a bucket, serialized as the
/// `<AccessMonitorConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AccessMonitorConfiguration {
    /// The access tracking status of the bucket. Valid values are `Enabled` and
    /// `Disabled`.
    #[serde(rename = "Status", skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

// ===== put_bucket_access_monitor =====

/// Request for
/// [`Client::put_bucket_access_monitor`](crate::client::Client::put_bucket_access_monitor).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketAccessMonitorRequest { access_monitor_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketAccessMonitorRequest;
///
/// let request = PutBucketAccessMonitorRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketAccessMonitorRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The access tracking status to apply.
    pub access_monitor_configuration: Option<AccessMonitorConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketAccessMonitorRequest {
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

impl PutBucketAccessMonitorRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_access_monitor_configuration(
        mut self,
        access_monitor_configuration: AccessMonitorConfiguration,
    ) -> Self {
        self.access_monitor_configuration = Some(access_monitor_configuration);
        self
    }
}

/// The result for the PutBucketAccessMonitor operation.
#[derive(Debug, Default)]
pub struct PutBucketAccessMonitorResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketAccessMonitorResult {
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

// ===== get_bucket_access_monitor =====

/// Request for
/// [`Client::get_bucket_access_monitor`](crate::client::Client::get_bucket_access_monitor).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketAccessMonitorRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketAccessMonitorRequest;
///
/// let request = GetBucketAccessMonitorRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketAccessMonitorRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketAccessMonitorRequest {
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

impl GetBucketAccessMonitorRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketAccessMonitor operation.
#[derive(Debug, Default)]
pub struct GetBucketAccessMonitorResult {
    /// The container that stores the access tracking status of the bucket. `None`
    /// when the response carries no body.
    pub access_monitor_configuration: Option<AccessMonitorConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketAccessMonitorResult {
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
