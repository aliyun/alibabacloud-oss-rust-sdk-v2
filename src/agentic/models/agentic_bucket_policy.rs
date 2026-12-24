//! Agentic bucket policy operations: the resource policy attached to an agentic
//! bucket, which travels as a JSON document rather than an XML body.

use crate::Headers;
use crate::models::RequestCommon;
use std::collections::HashMap;

// ===== put_agentic_bucket_policy =====

/// Request for the PutAgenticBucketPolicy operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutAgenticBucketPolicyRequest { body, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::PutAgenticBucketPolicyRequest;
///
/// let request = PutAgenticBucketPolicyRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutAgenticBucketPolicyRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// The policy of the agentic bucket, written as a JSON document that
    /// carries the `Version` and `Statement` elements. The document is the
    /// request body and is sent verbatim.
    pub body: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutAgenticBucketPolicyRequest {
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

impl PutAgenticBucketPolicyRequest {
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

/// The result for the PutAgenticBucketPolicy operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct PutAgenticBucketPolicyResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutAgenticBucketPolicyResult {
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

// ===== get_agentic_bucket_policy =====

/// Request for the GetAgenticBucketPolicy operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetAgenticBucketPolicyRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::GetAgenticBucketPolicyRequest;
///
/// let request = GetAgenticBucketPolicyRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetAgenticBucketPolicyRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetAgenticBucketPolicyRequest {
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

impl GetAgenticBucketPolicyRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetAgenticBucketPolicy operation.
#[derive(Debug, Default)]
pub struct GetAgenticBucketPolicyResult {
    /// The policy of the agentic bucket, read back as the JSON document that was
    /// written. `None` when the response carries no body.
    pub body: Option<String>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetAgenticBucketPolicyResult {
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

// ===== delete_agentic_bucket_policy =====

/// Request for the DeleteAgenticBucketPolicy operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteAgenticBucketPolicyRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::DeleteAgenticBucketPolicyRequest;
///
/// let request = DeleteAgenticBucketPolicyRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteAgenticBucketPolicyRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteAgenticBucketPolicyRequest {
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

impl DeleteAgenticBucketPolicyRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteAgenticBucketPolicy operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct DeleteAgenticBucketPolicyResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteAgenticBucketPolicyResult {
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
