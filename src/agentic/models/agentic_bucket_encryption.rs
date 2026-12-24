//! Agentic bucket encryption operations: the default server-side encryption
//! method of an agentic bucket.

use crate::Headers;
use crate::models::RequestCommon;
use crate::models::ServerSideEncryptionRule;
use std::collections::HashMap;

// ===== put_agentic_bucket_encryption =====

/// Request for the PutAgenticBucketEncryption operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutAgenticBucketEncryptionRequest { server_side_encryption_rule, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::PutAgenticBucketEncryptionRequest;
///
/// let request = PutAgenticBucketEncryptionRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutAgenticBucketEncryptionRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// The server-side encryption rule of the agentic bucket.
    pub server_side_encryption_rule: Option<ServerSideEncryptionRule>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutAgenticBucketEncryptionRequest {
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

impl PutAgenticBucketEncryptionRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_server_side_encryption_rule(
        mut self,
        server_side_encryption_rule: ServerSideEncryptionRule,
    ) -> Self {
        self.server_side_encryption_rule = Some(server_side_encryption_rule);
        self
    }
}

/// The result for the PutAgenticBucketEncryption operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct PutAgenticBucketEncryptionResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutAgenticBucketEncryptionResult {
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

// ===== get_agentic_bucket_encryption =====

/// Request for the GetAgenticBucketEncryption operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetAgenticBucketEncryptionRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::GetAgenticBucketEncryptionRequest;
///
/// let request = GetAgenticBucketEncryptionRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetAgenticBucketEncryptionRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetAgenticBucketEncryptionRequest {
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

impl GetAgenticBucketEncryptionRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetAgenticBucketEncryption operation.
#[derive(Debug, Default)]
pub struct GetAgenticBucketEncryptionResult {
    /// The server-side encryption rule of the agentic bucket. `None` when the
    /// response carries no body.
    pub server_side_encryption_rule: Option<ServerSideEncryptionRule>,
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetAgenticBucketEncryptionResult {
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

// ===== delete_agentic_bucket_encryption =====

/// Request for the DeleteAgenticBucketEncryption operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteAgenticBucketEncryptionRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::DeleteAgenticBucketEncryptionRequest;
///
/// let request = DeleteAgenticBucketEncryptionRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteAgenticBucketEncryptionRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteAgenticBucketEncryptionRequest {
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

impl DeleteAgenticBucketEncryptionRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteAgenticBucketEncryption operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct DeleteAgenticBucketEncryptionResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteAgenticBucketEncryptionResult {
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
