//! Bucket resource group operations: the resource group a bucket belongs to.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared resource group shape =====

/// The container that stores the resource group of a bucket, serialized as the
/// `<BucketResourceGroupConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct BucketResourceGroupConfiguration {
    /// The ID of the resource group the bucket belongs to. OSS organizes resources
    /// into resource groups so that they can be administered and billed as a set; a
    /// bucket created without naming one lands in the default resource group of the
    /// account. That group has an ID of its own rather than a fixed placeholder, so a
    /// write that means to move back reads the ID first or sends an empty one.
    #[serde(rename = "ResourceGroupId", skip_serializing_if = "Option::is_none")]
    pub resource_group_id: Option<String>,
}

// ===== put_bucket_resource_group =====

/// Request for
/// [`Client::put_bucket_resource_group`](crate::client::Client::put_bucket_resource_group).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketResourceGroupRequest { bucket_resource_group_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
#[derive(Default)]
pub struct PutBucketResourceGroupRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The resource group to move the bucket into. An ID the account does not own or
    /// cannot use is refused with `ResourceGroupIdPreCheckError`, and a configuration that
    /// leaves the ID out altogether is refused with `MalformedXML`. An empty ID is accepted
    /// and reads back as the default group, which is the way a bucket is moved back: the
    /// operation has no Delete counterpart.
    pub bucket_resource_group_configuration: Option<BucketResourceGroupConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketResourceGroupRequest {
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

/// The result for the PutBucketResourceGroup operation.
#[derive(Debug, Default)]
pub struct PutBucketResourceGroupResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketResourceGroupResult {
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

// ===== get_bucket_resource_group =====

/// Request for
/// [`Client::get_bucket_resource_group`](crate::client::Client::get_bucket_resource_group).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketResourceGroupRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
#[derive(Default)]
pub struct GetBucketResourceGroupRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketResourceGroupRequest {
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

/// The result for the GetBucketResourceGroup operation.
#[derive(Debug, Default)]
pub struct GetBucketResourceGroupResult {
    /// The container that stores the resource group read back from the bucket. `None`
    /// when the response carries no body. The setting always has something to report:
    /// a bucket created without an explicit resource group answers with the ID of the
    /// default resource group of the account, so the read does not fail the way an
    /// unset logging or encryption configuration does.
    pub bucket_resource_group_configuration: Option<BucketResourceGroupConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketResourceGroupResult {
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
