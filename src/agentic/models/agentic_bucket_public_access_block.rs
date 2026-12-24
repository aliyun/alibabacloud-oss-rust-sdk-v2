//! Agentic bucket public access block operations: the Block Public Access
//! configuration of an agentic bucket.

use crate::Headers;
use crate::models::PublicAccessBlockConfiguration;
use crate::models::RequestCommon;
use std::collections::HashMap;

// ===== put_agentic_bucket_public_access_block =====

/// Request for the PutAgenticBucketPublicAccessBlock operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutAgenticBucketPublicAccessBlockRequest { public_access_block_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::PutAgenticBucketPublicAccessBlockRequest;
///
/// let request = PutAgenticBucketPublicAccessBlockRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutAgenticBucketPublicAccessBlockRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// The Block Public Access configuration of the agentic bucket.
    pub public_access_block_configuration: Option<PublicAccessBlockConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutAgenticBucketPublicAccessBlockRequest {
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

impl PutAgenticBucketPublicAccessBlockRequest {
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

/// The result for the PutAgenticBucketPublicAccessBlock operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct PutAgenticBucketPublicAccessBlockResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutAgenticBucketPublicAccessBlockResult {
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

// ===== get_agentic_bucket_public_access_block =====

/// Request for the GetAgenticBucketPublicAccessBlock operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetAgenticBucketPublicAccessBlockRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::GetAgenticBucketPublicAccessBlockRequest;
///
/// let request = GetAgenticBucketPublicAccessBlockRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetAgenticBucketPublicAccessBlockRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetAgenticBucketPublicAccessBlockRequest {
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

impl GetAgenticBucketPublicAccessBlockRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetAgenticBucketPublicAccessBlock operation.
#[derive(Debug, Default)]
pub struct GetAgenticBucketPublicAccessBlockResult {
    /// The Block Public Access configuration of the agentic bucket. `None`
    /// when the response carries no body.
    pub public_access_block_configuration: Option<PublicAccessBlockConfiguration>,
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetAgenticBucketPublicAccessBlockResult {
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

// ===== delete_agentic_bucket_public_access_block =====

/// Request for the DeleteAgenticBucketPublicAccessBlock operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteAgenticBucketPublicAccessBlockRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::DeleteAgenticBucketPublicAccessBlockRequest;
///
/// let request = DeleteAgenticBucketPublicAccessBlockRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteAgenticBucketPublicAccessBlockRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteAgenticBucketPublicAccessBlockRequest {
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

impl DeleteAgenticBucketPublicAccessBlockRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteAgenticBucketPublicAccessBlock operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct DeleteAgenticBucketPublicAccessBlockResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteAgenticBucketPublicAccessBlockResult {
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
