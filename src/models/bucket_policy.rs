//! Bucket policy operations: the resource policy attached to a bucket, and the
//! public-access verdict derived from it.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared policy shapes =====

/// The container that stores the public-access verdict derived from the bucket
/// policy, serialized as the `<PolicyStatus>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PolicyStatus {
    /// Indicates whether the current bucket policy allows public access.
    #[serde(rename = "IsPublic", skip_serializing_if = "Option::is_none")]
    pub is_public: Option<bool>,
}

// ===== put_bucket_policy =====

/// Request for [`Client::put_bucket_policy`](crate::client::Client::put_bucket_policy).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketPolicyRequest { body, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketPolicyRequest;
///
/// let request = PutBucketPolicyRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketPolicyRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The bucket policy, written as a JSON document that carries the `Version` and
    /// `Statement` elements. A statement that grants public access is only accepted
    /// while the bucket allows public access.
    pub body: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketPolicyRequest {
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

impl PutBucketPolicyRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into());
        self
    }
}

/// The result for the PutBucketPolicy operation.
#[derive(Debug, Default)]
pub struct PutBucketPolicyResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketPolicyResult {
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

// ===== get_bucket_policy =====

/// Request for [`Client::get_bucket_policy`](crate::client::Client::get_bucket_policy).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketPolicyRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketPolicyRequest;
///
/// let request = GetBucketPolicyRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketPolicyRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketPolicyRequest {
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

impl GetBucketPolicyRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketPolicy operation.
#[derive(Debug, Default)]
pub struct GetBucketPolicyResult {
    /// The bucket policy, read back as the JSON document that was written. `None`
    /// when the response carries no body.
    pub body: Option<String>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketPolicyResult {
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

// ===== delete_bucket_policy =====

/// Request for [`Client::delete_bucket_policy`](crate::client::Client::delete_bucket_policy).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteBucketPolicyRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteBucketPolicyRequest;
///
/// let request = DeleteBucketPolicyRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteBucketPolicyRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketPolicyRequest {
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

impl DeleteBucketPolicyRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteBucketPolicy operation.
#[derive(Debug, Default)]
pub struct DeleteBucketPolicyResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteBucketPolicyResult {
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

// ===== get_bucket_policy_status =====

/// Request for
/// [`Client::get_bucket_policy_status`](crate::client::Client::get_bucket_policy_status).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketPolicyStatusRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketPolicyStatusRequest;
///
/// let request = GetBucketPolicyStatusRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketPolicyStatusRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketPolicyStatusRequest {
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

impl GetBucketPolicyStatusRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketPolicyStatus operation.
#[derive(Debug, Default)]
pub struct GetBucketPolicyStatusResult {
    /// The container that stores the public-access verdict of the bucket policy.
    /// `None` when the response carries no body.
    pub policy_status: Option<PolicyStatus>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketPolicyStatusResult {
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
