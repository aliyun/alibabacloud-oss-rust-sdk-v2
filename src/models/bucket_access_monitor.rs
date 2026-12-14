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
    /// The access tracking status of the bucket. The service knows only the two values
    /// below, and compares them case-sensitively.
    ///
    /// * `Enabled`: access tracking is enabled.
    /// * `Disabled`: access tracking is disabled.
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
#[derive(Default)]
pub struct PutBucketAccessMonitorRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The request body schema, which the operation requires. It is sent as it is built
    /// here, and a container without a usable status comes back as `MalformedXML`.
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

/// The result for the GetBucketAccessMonitor operation.
#[derive(Debug, Default)]
pub struct GetBucketAccessMonitorResult {
    /// The setting read back from the bucket. Every bucket has a tracking state — a bucket
    /// nobody configured answers with `Disabled` — so the read never refuses the way an
    /// unset logging, encryption or transfer acceleration configuration does.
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
