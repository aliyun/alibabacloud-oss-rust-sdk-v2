//! Object ACL operations.

use super::RequestCommon;
use crate::Headers;
use crate::models::AccessControlPolicy;
use std::collections::HashMap;

// ===== get_object_acl =====

/// Request for [`Client::get_object_acl`](crate::client::Client::get_object_acl).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally (`GetObjectAclRequest { bucket, key, ..Default::default() }`) or
/// assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetObjectAclRequest;
///
/// let request = GetObjectAclRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct GetObjectAclRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the source object.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetObjectAclRequest {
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

impl GetObjectAclRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }
}

/// The result for the GetObjectAcl operation.
///
/// The XML body is the complete [`AccessControlPolicy`] tree.
#[derive(Debug, Default)]
pub struct GetObjectAclResult {
    /// The container that stores the ACL policy. `None` when the response
    /// carries no body.
    pub access_control_policy: Option<AccessControlPolicy>,

    /// Version of the object.
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetObjectAclResult {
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

    /// The ACL of the object, or `""` when the server did not return one.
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

    /// Version of the object, or `""` when the server did not return one.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }
}

// ===== put_object_acl =====

/// Request for [`Client::put_object_acl`](crate::client::Client::put_object_acl).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutObjectAclRequest;
///
/// let request = PutObjectAclRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct PutObjectAclRequest {
    /// The name of the bucket containing the objects.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The access control list (ACL) of the object.
    /// Accepted values: public-read-write, public-read, private, default
    pub object_acl: Option<String>,
    /// The version ID of the source object.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutObjectAclRequest {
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

impl PutObjectAclRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    #[inline]
    pub fn with_object_acl(mut self, object_acl: impl Into<String>) -> Self {
        self.object_acl = Some(object_acl.into());
        self
    }

    #[inline]
    pub fn with_version_id(mut self, version_id: impl Into<String>) -> Self {
        self.version_id = Some(version_id.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct PutObjectAclResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutObjectAclResult {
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

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }
}
