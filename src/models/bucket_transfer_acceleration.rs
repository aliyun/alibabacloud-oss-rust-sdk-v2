//! Bucket transfer acceleration operations: the acceleration setting of a bucket.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared transfer acceleration shape =====

/// The container that stores the transfer acceleration setting of a bucket, serialized
/// as the `<TransferAccelerationConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TransferAccelerationConfiguration {
    /// Specifies whether to enable transfer acceleration for the bucket. Valid values
    /// are `true` and `false`.
    #[serde(rename = "Enabled", skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

// ===== put_bucket_transfer_acceleration =====

/// Request for
/// [`Client::put_bucket_transfer_acceleration`](crate::client::Client::put_bucket_transfer_acceleration).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketTransferAccelerationRequest { transfer_acceleration_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketTransferAccelerationRequest;
///
/// let request = PutBucketTransferAccelerationRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketTransferAccelerationRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The transfer acceleration setting to apply.
    pub transfer_acceleration_configuration: Option<TransferAccelerationConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketTransferAccelerationRequest {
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

impl PutBucketTransferAccelerationRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_transfer_acceleration_configuration(
        mut self,
        transfer_acceleration_configuration: TransferAccelerationConfiguration,
    ) -> Self {
        self.transfer_acceleration_configuration = Some(transfer_acceleration_configuration);
        self
    }
}

/// The result for the PutBucketTransferAcceleration operation.
#[derive(Debug, Default)]
pub struct PutBucketTransferAccelerationResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketTransferAccelerationResult {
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

// ===== get_bucket_transfer_acceleration =====

/// Request for
/// [`Client::get_bucket_transfer_acceleration`](crate::client::Client::get_bucket_transfer_acceleration).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketTransferAccelerationRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketTransferAccelerationRequest;
///
/// let request = GetBucketTransferAccelerationRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketTransferAccelerationRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketTransferAccelerationRequest {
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

impl GetBucketTransferAccelerationRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketTransferAcceleration operation.
#[derive(Debug, Default)]
pub struct GetBucketTransferAccelerationResult {
    /// The container that stores the transfer acceleration setting of the bucket.
    /// `None` when the response carries no body.
    pub transfer_acceleration_configuration: Option<TransferAccelerationConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketTransferAccelerationResult {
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
