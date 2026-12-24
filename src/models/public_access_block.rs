//! Public access block operations: the account-level and the bucket-level Block Public Access
//! configurations.
//!
//! The same container shape serves both levels, so the six operations share
//! [`PublicAccessBlockConfiguration`]: the three without a `bucket` field address the account
//! through the endpoint host, and the three with it address one bucket.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared public access block shape =====

/// The container in which the Block Public Access configurations are stored, serialized as the
/// `<PublicAccessBlockConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PublicAccessBlockConfiguration {
    /// Specifies whether to enable Block Public Access. Valid values are `true` and
    /// `false`.
    #[serde(rename = "BlockPublicAccess", skip_serializing_if = "Option::is_none")]
    pub block_public_access: Option<bool>,
}

// ===== put_public_access_block =====

/// Request for
/// [`Client::put_public_access_block`](crate::client::Client::put_public_access_block).
///
/// The operation addresses the account, so it carries no bucket.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutPublicAccessBlockRequest { public_access_block_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutPublicAccessBlockRequest;
/// use alibabacloud_oss_v2::models::PublicAccessBlockConfiguration;
///
/// let request = PutPublicAccessBlockRequest::default()
///     .with_public_access_block_configuration(PublicAccessBlockConfiguration::default());
/// ```
#[derive(Default)]
pub struct PutPublicAccessBlockRequest {
    /// The request body schema, which the operation requires.
    pub public_access_block_configuration: Option<PublicAccessBlockConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutPublicAccessBlockRequest {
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

impl PutPublicAccessBlockRequest {
    #[inline]
    pub fn with_public_access_block_configuration(
        mut self,
        public_access_block_configuration: PublicAccessBlockConfiguration,
    ) -> Self {
        self.public_access_block_configuration = Some(public_access_block_configuration);
        self
    }
}

/// The result for the PutPublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct PutPublicAccessBlockResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutPublicAccessBlockResult {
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

// ===== get_public_access_block =====

/// Request for
/// [`Client::get_public_access_block`](crate::client::Client::get_public_access_block).
///
/// The operation addresses the account, so it carries no bucket.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetPublicAccessBlockRequest { ..Default::default() }`) or assign the fields directly; reach
/// new OSS features through `set_header`/`set_parameter`.
#[derive(Default)]
pub struct GetPublicAccessBlockRequest {
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetPublicAccessBlockRequest {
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

/// The result for the GetPublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct GetPublicAccessBlockResult {
    /// The container in which the Block Public Access configurations are stored.
    pub public_access_block_configuration: Option<PublicAccessBlockConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetPublicAccessBlockResult {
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

// ===== delete_public_access_block =====

/// Request for
/// [`Client::delete_public_access_block`](crate::client::Client::delete_public_access_block).
///
/// The operation addresses the account, so it carries no bucket.
///
/// Typed property fields are `pub`: construct it literally
/// (`DeletePublicAccessBlockRequest { ..Default::default() }`) or assign the fields directly;
/// reach new OSS features through `set_header`/`set_parameter`.
#[derive(Default)]
pub struct DeletePublicAccessBlockRequest {
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeletePublicAccessBlockRequest {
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

/// The result for the DeletePublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct DeletePublicAccessBlockResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeletePublicAccessBlockResult {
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

// ===== put_bucket_public_access_block =====

/// Request for
/// [`Client::put_bucket_public_access_block`](crate::client::Client::put_bucket_public_access_block).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketPublicAccessBlockRequest { bucket, public_access_block_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketPublicAccessBlockRequest;
///
/// let request = PutBucketPublicAccessBlockRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketPublicAccessBlockRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The request body schema, which the operation requires.
    pub public_access_block_configuration: Option<PublicAccessBlockConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketPublicAccessBlockRequest {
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

impl PutBucketPublicAccessBlockRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_public_access_block_configuration(
        mut self,
        public_access_block_configuration: PublicAccessBlockConfiguration,
    ) -> Self {
        self.public_access_block_configuration = Some(public_access_block_configuration);
        self
    }
}

/// The result for the PutBucketPublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct PutBucketPublicAccessBlockResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketPublicAccessBlockResult {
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

// ===== get_bucket_public_access_block =====

/// Request for
/// [`Client::get_bucket_public_access_block`](crate::client::Client::get_bucket_public_access_block).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketPublicAccessBlockRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketPublicAccessBlockRequest;
///
/// let request = GetBucketPublicAccessBlockRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketPublicAccessBlockRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketPublicAccessBlockRequest {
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

impl GetBucketPublicAccessBlockRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketPublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct GetBucketPublicAccessBlockResult {
    /// The container in which the Block Public Access configurations are stored.
    pub public_access_block_configuration: Option<PublicAccessBlockConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketPublicAccessBlockResult {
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

// ===== delete_bucket_public_access_block =====

/// Request for
/// [`Client::delete_bucket_public_access_block`](
///     crate::client::Client::delete_bucket_public_access_block).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteBucketPublicAccessBlockRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteBucketPublicAccessBlockRequest;
///
/// let request = DeleteBucketPublicAccessBlockRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteBucketPublicAccessBlockRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketPublicAccessBlockRequest {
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

impl DeleteBucketPublicAccessBlockRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteBucketPublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct DeleteBucketPublicAccessBlockResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteBucketPublicAccessBlockResult {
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
