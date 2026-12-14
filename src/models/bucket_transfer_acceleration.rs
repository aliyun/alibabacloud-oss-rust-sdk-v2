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
    /// Whether objects in the bucket are served through the acceleration endpoint. The
    /// acceleration domain of the account has to be enabled in the console before the
    /// setting means anything, but the flag itself is per bucket, and disabling it through
    /// this element is what the setting has instead of a Delete counterpart: once a bucket
    /// has carried the container, the read keeps answering with `false` rather than
    /// refusing again.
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
#[derive(Default)]
pub struct PutBucketTransferAccelerationRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The setting to write, carried in the XML request body. The operation takes the
    /// whole container rather than merging it, so a write of `<Enabled>true</Enabled>`
    /// and a write of `<Enabled>false</Enabled>` are the only two states, and disabling
    /// is what the operation has instead of a Delete counterpart. A container that leaves
    /// the element out is serialized faithfully and refused with `MalformedXML`.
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

/// The result for the GetBucketTransferAcceleration operation.
#[derive(Debug, Default)]
pub struct GetBucketTransferAccelerationResult {
    /// The container that stores the setting read back from the bucket. `None` when the
    /// response carries no body. A bucket that never carried the container refuses the read
    /// with `NoSuchTransferAccelerationConfiguration`, the way an unset logging or encryption
    /// configuration does.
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
