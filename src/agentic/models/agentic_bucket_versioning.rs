//! Agentic bucket versioning operations: the versioning state of an agentic
//! bucket. The API group has no Delete versioning operation.

use crate::Headers;
use crate::models::RequestCommon;
use crate::models::VersioningConfiguration;
use std::collections::HashMap;

// ===== put_agentic_bucket_versioning =====

/// Request for the PutAgenticBucketVersioning operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutAgenticBucketVersioningRequest { versioning_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::PutAgenticBucketVersioningRequest;
///
/// let request = PutAgenticBucketVersioningRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutAgenticBucketVersioningRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// The versioning configuration of the agentic bucket.
    pub versioning_configuration: Option<VersioningConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutAgenticBucketVersioningRequest {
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

impl PutAgenticBucketVersioningRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_versioning_configuration(
        mut self,
        versioning_configuration: VersioningConfiguration,
    ) -> Self {
        self.versioning_configuration = Some(versioning_configuration);
        self
    }
}

/// The result for the PutAgenticBucketVersioning operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct PutAgenticBucketVersioningResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutAgenticBucketVersioningResult {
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

// ===== get_agentic_bucket_versioning =====

/// Request for the GetAgenticBucketVersioning operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetAgenticBucketVersioningRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::GetAgenticBucketVersioningRequest;
///
/// let request = GetAgenticBucketVersioningRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetAgenticBucketVersioningRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetAgenticBucketVersioningRequest {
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

impl GetAgenticBucketVersioningRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetAgenticBucketVersioning operation.
#[derive(Debug, Default)]
pub struct GetAgenticBucketVersioningResult {
    /// The versioning state of the agentic bucket. `None` when the response
    /// carries no body.
    pub versioning_configuration: Option<VersioningConfiguration>,
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetAgenticBucketVersioningResult {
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
