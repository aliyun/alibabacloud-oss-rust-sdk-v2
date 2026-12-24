//! Bucket encryption operations: the default server-side encryption method of a
//! bucket.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared encryption shapes =====

/// The container that stores the default server-side encryption method, serialized
/// as the `<ApplyServerSideEncryptionByDefault>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ApplyServerSideEncryptionByDefault {
    /// The server-side encryption algorithm that is used to encrypt objects in the
    /// bucket by default. Valid values are `KMS`, `AES256`, and `SM4`.
    #[serde(rename = "SSEAlgorithm", skip_serializing_if = "Option::is_none")]
    pub sse_algorithm: Option<String>,

    /// The ID of the customer master key (CMK) that is managed by KMS. This
    /// parameter is available only if you set the SSEAlgorithm parameter to KMS.
    #[serde(rename = "KMSMasterKeyID", skip_serializing_if = "Option::is_none")]
    pub kms_master_key_id: Option<String>,

    /// The algorithm that is used to encrypt objects. This parameter is available
    /// only if you set the SSEAlgorithm parameter to KMS. Valid values are `SM4`
    /// and, when left empty, `AES256`.
    #[serde(rename = "KMSDataEncryption", skip_serializing_if = "Option::is_none")]
    pub kms_data_encryption: Option<String>,
}

/// The container that stores the server-side encryption rule of a bucket,
/// serialized as the `<ServerSideEncryptionRule>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ServerSideEncryptionRule {
    /// The container that stores the default server-side encryption method.
    #[serde(
        rename = "ApplyServerSideEncryptionByDefault",
        skip_serializing_if = "Option::is_none"
    )]
    pub apply_server_side_encryption_by_default: Option<ApplyServerSideEncryptionByDefault>,
}

// ===== put_bucket_encryption =====

/// Request for [`Client::put_bucket_encryption`](crate::client::Client::put_bucket_encryption).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketEncryptionRequest { server_side_encryption_rule, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketEncryptionRequest;
///
/// let request = PutBucketEncryptionRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketEncryptionRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The encryption rule to apply.
    pub server_side_encryption_rule: Option<ServerSideEncryptionRule>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketEncryptionRequest {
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

impl PutBucketEncryptionRequest {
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

/// The result for the PutBucketEncryption operation.
#[derive(Debug, Default)]
pub struct PutBucketEncryptionResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketEncryptionResult {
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

// ===== get_bucket_encryption =====

/// Request for [`Client::get_bucket_encryption`](crate::client::Client::get_bucket_encryption).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketEncryptionRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketEncryptionRequest;
///
/// let request = GetBucketEncryptionRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketEncryptionRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketEncryptionRequest {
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

impl GetBucketEncryptionRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketEncryption operation.
#[derive(Debug, Default)]
pub struct GetBucketEncryptionResult {
    /// The container that stores the server-side encryption rule of the bucket.
    /// `None` when the response carries no body.
    pub server_side_encryption_rule: Option<ServerSideEncryptionRule>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketEncryptionResult {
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

// ===== delete_bucket_encryption =====

/// Request for [`Client::delete_bucket_encryption`](crate::client::Client::delete_bucket_encryption).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteBucketEncryptionRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteBucketEncryptionRequest;
///
/// let request = DeleteBucketEncryptionRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteBucketEncryptionRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketEncryptionRequest {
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

impl DeleteBucketEncryptionRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteBucketEncryption operation.
#[derive(Debug, Default)]
pub struct DeleteBucketEncryptionResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteBucketEncryptionResult {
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
