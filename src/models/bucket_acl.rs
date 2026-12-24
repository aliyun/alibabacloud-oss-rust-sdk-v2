//! Bucket ACL operations.

use super::AccessControlPolicy;
use super::RequestCommon;
use crate::Headers;
use std::collections::HashMap;

// ===== get_bucket_acl =====

/// Request for [`Client::get_bucket_acl`](crate::client::Client::get_bucket_acl).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketAclRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketAclRequest;
///
/// let request = GetBucketAclRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketAclRequest {
    /// The name of the bucket containing the objects.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketAclRequest {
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

impl GetBucketAclRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketAcl operation.
///
/// The XML body is the complete [`AccessControlPolicy`] tree.
#[derive(Debug, Default)]
pub struct GetBucketAclResult {
    /// The container that stores the ACL policy. `None` when the response
    /// carries no body.
    pub access_control_policy: Option<AccessControlPolicy>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketAclResult {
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

    /// The ACL of the bucket, or `""` when the server did not return one.
    ///
    /// Convenience shortcut for
    /// `access_control_policy.access_control_list.grant`; read the struct
    /// members directly when the full tree is needed.
    #[inline]
    pub fn acl(&self) -> &str {
        self.access_control_policy
            .as_ref()
            .and_then(|p| p.access_control_list.as_ref())
            .and_then(|l| l.grant.as_deref())
            .unwrap_or("")
    }
}

// ===== put_bucket_acl =====

/// Request for [`Client::put_bucket_acl`](crate::client::Client::put_bucket_acl).
///
/// Typed property fields are `pub`: construct it literally or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketAclRequest;
///
/// let request = PutBucketAclRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketAclRequest {
    /// The name of the bucket containing the objects.
    pub bucket: Option<String>,
    /// The access control list (ACL) of the bucket.
    /// Possible value: public-read-write, public-read, private.
    pub acl: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketAclRequest {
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

impl PutBucketAclRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_acl(mut self, acl: impl Into<String>) -> Self {
        self.acl = Some(acl.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct PutBucketAclResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutBucketAclResult {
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
