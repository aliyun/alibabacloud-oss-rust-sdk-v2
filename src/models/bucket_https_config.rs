//! Bucket HTTPS configuration operations: the TLS version and cipher suite settings of a
//! bucket.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared https configuration shapes =====

/// The container that stores the TLS version configurations, serialized as the `<TLS>` XML
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Tls {
    /// Specifies whether to enable TLS version management for the bucket.
    #[serde(rename = "Enable", skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,

    /// The TLS versions, for example `TLSv1.2` and `TLSv1.3`.
    #[serde(rename = "TLSVersion", default, skip_serializing_if = "Vec::is_empty")]
    pub tls_versions: Vec<String>,
}

/// The container that stores the cipher suite configurations, serialized as the
/// `<CipherSuite>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CipherSuite {
    /// Specifies whether to enable the cipher suite configuration.
    #[serde(rename = "Enable", skip_serializing_if = "Option::is_none")]
    pub enable: Option<bool>,

    /// Specifies whether only the strong cipher suites are used.
    #[serde(rename = "StrongCipherSuite", skip_serializing_if = "Option::is_none")]
    pub strong_cipher_suite: Option<bool>,

    /// The TLS 1.2 cipher suites used when `strong_cipher_suite` is `false`.
    #[serde(
        rename = "CustomCipherSuite",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub custom_cipher_suites: Vec<String>,

    /// The TLS 1.3 cipher suites used when `strong_cipher_suite` is `false`.
    #[serde(
        rename = "TLS13CustomCipherSuite",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub tls13_custom_cipher_suites: Vec<String>,
}

/// The container that stores the HTTPS configuration of a bucket, serialized as the
/// `<HttpsConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct HttpsConfiguration {
    /// The container that stores the TLS version configurations.
    #[serde(rename = "TLS", skip_serializing_if = "Option::is_none")]
    pub tls: Option<Tls>,

    /// The container that stores the cipher suite configurations.
    #[serde(rename = "CipherSuite", skip_serializing_if = "Option::is_none")]
    pub cipher_suite: Option<CipherSuite>,
}

// ===== put_bucket_https_config =====

/// Request for
/// [`Client::put_bucket_https_config`](crate::client::Client::put_bucket_https_config).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketHttpsConfigRequest { https_configuration, ..Default::default() }`) or assign
/// the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketHttpsConfigRequest;
///
/// let request = PutBucketHttpsConfigRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketHttpsConfigRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The request body schema, which the operation requires.
    pub https_configuration: Option<HttpsConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketHttpsConfigRequest {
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

impl PutBucketHttpsConfigRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_https_configuration(mut self, https_configuration: HttpsConfiguration) -> Self {
        self.https_configuration = Some(https_configuration);
        self
    }
}

/// The result for the PutBucketHttpsConfig operation.
#[derive(Debug, Default)]
pub struct PutBucketHttpsConfigResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketHttpsConfigResult {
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

// ===== get_bucket_https_config =====

/// Request for
/// [`Client::get_bucket_https_config`](crate::client::Client::get_bucket_https_config).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketHttpsConfigRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketHttpsConfigRequest;
///
/// let request = GetBucketHttpsConfigRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketHttpsConfigRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketHttpsConfigRequest {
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

impl GetBucketHttpsConfigRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketHttpsConfig operation.
#[derive(Debug, Default)]
pub struct GetBucketHttpsConfigResult {
    /// The container that stores the HTTPS configurations of the bucket.
    pub https_configuration: Option<HttpsConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketHttpsConfigResult {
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
