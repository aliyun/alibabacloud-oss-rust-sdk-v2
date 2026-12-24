//! Object symlink operations.

use super::RequestCommon;
use crate::Headers;
use std::collections::HashMap;

// ===== put_symlink =====

/// Request for [`Client::put_symlink`](crate::client::Client::put_symlink).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutSymlinkRequest;
///
/// let request = PutSymlinkRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct PutSymlinkRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The target object to which the symbolic link points. The naming
    /// conventions for target objects are the same as those for objects.
    /// Similar to the object name, the target object name must be URL-encoded.
    /// The target object to which a symbolic link points cannot be a symbolic
    /// link.
    ///
    /// The value is written to the `x-oss-symlink-target` header verbatim, so a
    /// name that carries characters a header cannot hold has to arrive already
    /// encoded. [`GetSymlinkResult::symlink_target`] hands the header back
    /// verbatim too, so an encoded name round-trips unchanged.
    pub symlink_target: Option<String>,
    /// Specifies whether the PutSymlink operation overwrites the object that has
    /// the same name as that of the symbolic link you want to create.
    /// If you do not specify the x-oss-forbid-overwrite header or if you set the
    /// x-oss-forbid-overwrite header to false, the object that has the same name
    /// is overwritten. If you set the x-oss-forbid-overwrite header to true, the
    /// object that has the same name cannot be overwritten.
    pub forbid_overwrite: Option<String>,
    /// The access control list (ACL) of the object. Default value: default.
    /// Valid values: default, private, public-read, public-read-write.
    pub object_acl: Option<String>,
    /// The storage class of the object. Default value: Standard.
    /// Valid values: Standard, IA, Archive, ColdArchive.
    pub storage_class: Option<String>,
    /// User-defined metadata, serialized as `x-oss-meta-*` request headers.
    pub metadata: HashMap<String, String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutSymlinkRequest {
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

impl PutSymlinkRequest {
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
    pub fn with_symlink_target(mut self, symlink_target: impl Into<String>) -> Self {
        self.symlink_target = Some(symlink_target.into());
        self
    }

    #[inline]
    pub fn with_forbid_overwrite(mut self, forbid_overwrite: impl Into<String>) -> Self {
        self.forbid_overwrite = Some(forbid_overwrite.into());
        self
    }

    #[inline]
    pub fn with_object_acl(mut self, object_acl: impl Into<String>) -> Self {
        self.object_acl = Some(object_acl.into());
        self
    }

    #[inline]
    pub fn with_storage_class(mut self, storage_class: impl Into<String>) -> Self {
        self.storage_class = Some(storage_class.into());
        self
    }

    #[inline]
    pub fn with_metadata(mut self, metadata: HashMap<String, String>) -> Self {
        self.metadata = metadata;
        self
    }
}

/// The result for the PutSymlink operation.
#[derive(Debug, Default)]
pub struct PutSymlinkResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutSymlinkResult {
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

// ===== get_symlink =====

/// Request for [`Client::get_symlink`](crate::client::Client::get_symlink).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetSymlinkRequest;
///
/// let request = GetSymlinkRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct GetSymlinkRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The name of the object.
    pub key: Option<String>,
    /// The version ID of the symbolic link.
    pub version_id: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetSymlinkRequest {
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

impl GetSymlinkRequest {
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

/// The result for the GetSymlink operation.
#[derive(Debug, Default)]
pub struct GetSymlinkResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl GetSymlinkResult {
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

    /// The target object to which the symbolic link points.
    ///
    /// The service reports the target in the URL-encoded form the API asks for, and
    /// the header is handed back verbatim rather than decoded.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn symlink_target(&self) -> &str {
        self.headers.get("x-oss-symlink-target").unwrap_or("")
    }

    /// Version of the object.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn version_id(&self) -> &str {
        self.headers.get("x-oss-version-id").unwrap_or("")
    }

    /// The entity tag (ETag) of the symbolic link.
    ///
    /// Returns "" when the server did not return this value.
    #[inline]
    pub fn etag(&self) -> &str {
        self.headers.get("ETag").unwrap_or("")
    }
}
