//! Bucket CORS operations: cross-origin resource sharing configuration.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared cors shapes =====

/// The container that stores a single cross-origin rule, serialized as the
/// `<CORSRule>` XML element.
///
/// Up to 10 CORS rules can be configured for a bucket. The XML message body in a
/// request can be up to 16 KB in size.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CORSRule {
    /// The origins from which cross-origin requests are allowed.
    #[serde(
        rename = "AllowedOrigin",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub allowed_origins: Vec<String>,

    /// The methods that you can use in cross-origin requests.
    #[serde(
        rename = "AllowedMethod",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub allowed_methods: Vec<String>,

    /// Specifies whether the headers specified by Access-Control-Request-Headers
    /// in the OPTIONS preflight request are allowed. Each header specified by
    /// Access-Control-Request-Headers must match the value of an AllowedHeader
    /// element. You can use only one asterisk (`*`) as the wildcard character.
    #[serde(
        rename = "AllowedHeader",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub allowed_headers: Vec<String>,

    /// The response headers for allowed access requests from applications, such
    /// as an XMLHttpRequest object in JavaScript. The asterisk (`*`) wildcard
    /// character is not supported.
    #[serde(
        rename = "ExposeHeader",
        default,
        skip_serializing_if = "Vec::is_empty"
    )]
    pub expose_headers: Vec<String>,

    /// The period of time within which the browser can cache the response to an
    /// OPTIONS preflight request for the specified resource. Unit: seconds.
    /// You can specify only one MaxAgeSeconds element in a CORS rule.
    #[serde(rename = "MaxAgeSeconds", skip_serializing_if = "Option::is_none")]
    pub max_age_seconds: Option<i64>,
}

/// The container that stores the cross-origin rules, serialized as the
/// `<CORSConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CORSConfiguration {
    /// The container that stores CORS rules. Up to 10 rules can be configured
    /// for a bucket.
    #[serde(rename = "CORSRule", default, skip_serializing_if = "Vec::is_empty")]
    pub cors_rules: Vec<CORSRule>,

    /// Indicates whether the Vary: Origin header was returned. Default value:
    /// false.
    /// - true: The Vary: Origin header is returned regardless whether the request
    ///   is a cross-origin request or whether the cross-origin request succeeds.
    /// - false: The Vary: Origin header is not returned.
    #[serde(rename = "ResponseVary", skip_serializing_if = "Option::is_none")]
    pub response_vary: Option<bool>,
}

// ===== put_bucket_cors =====

/// Request for [`Client::put_bucket_cors`](crate::client::Client::put_bucket_cors).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketCorsRequest { cors_configuration, ..Default::default() }`) or assign
/// the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketCorsRequest;
///
/// let request = PutBucketCorsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketCorsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The CORS rules to apply.
    pub cors_configuration: Option<CORSConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketCorsRequest {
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

impl PutBucketCorsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_cors_configuration(mut self, cors_configuration: CORSConfiguration) -> Self {
        self.cors_configuration = Some(cors_configuration);
        self
    }
}

/// The result for the PutBucketCors operation.
#[derive(Debug, Default)]
pub struct PutBucketCorsResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketCorsResult {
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

// ===== get_bucket_cors =====

/// Request for [`Client::get_bucket_cors`](crate::client::Client::get_bucket_cors).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketCorsRequest { bucket, ..Default::default() }`) or assign the fields
/// directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketCorsRequest;
///
/// let request = GetBucketCorsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketCorsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketCorsRequest {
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

impl GetBucketCorsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketCors operation.
#[derive(Debug, Default)]
pub struct GetBucketCorsResult {
    /// The container that stores the CORS configuration of the bucket. `None` when
    /// the response carries no body.
    pub cors_configuration: Option<CORSConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketCorsResult {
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

// ===== delete_bucket_cors =====

/// Request for [`Client::delete_bucket_cors`](crate::client::Client::delete_bucket_cors).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteBucketCorsRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteBucketCorsRequest;
///
/// let request = DeleteBucketCorsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteBucketCorsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketCorsRequest {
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

impl DeleteBucketCorsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteBucketCors operation.
#[derive(Debug, Default)]
pub struct DeleteBucketCorsResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteBucketCorsResult {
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

// ===== option_object =====

/// Request for [`Client::option_object`](crate::client::Client::option_object).
///
/// Typed property fields are `pub`: construct it literally
/// (`OptionObjectRequest { bucket, key, origin, access_control_request_method, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::OptionObjectRequest;
///
/// let request = OptionObjectRequest::default()
///     .with_bucket("example-bucket")
///     .with_key("example-object");
/// ```
#[derive(Default)]
pub struct OptionObjectRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The full path of the object.
    pub key: Option<String>,
    /// The origin of the request, which is used to identify a cross-origin request. Only one
    /// `Origin` header can be specified in a cross-origin request.
    pub origin: Option<String>,
    /// The method to be used in the actual cross-origin request. Only one
    /// `Access-Control-Request-Method` header can be specified in a cross-origin request.
    pub access_control_request_method: Option<String>,
    /// The custom headers to be sent in the actual cross-origin request, separated by commas (`,`).
    /// Multiple headers can be specified in a cross-origin request.
    pub access_control_request_headers: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl OptionObjectRequest {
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

impl OptionObjectRequest {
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
    pub fn with_origin(mut self, origin: impl Into<String>) -> Self {
        self.origin = Some(origin.into());
        self
    }

    #[inline]
    pub fn with_access_control_request_method(
        mut self,
        access_control_request_method: impl Into<String>,
    ) -> Self {
        self.access_control_request_method = Some(access_control_request_method.into());
        self
    }

    #[inline]
    pub fn with_access_control_request_headers(
        mut self,
        access_control_request_headers: impl Into<String>,
    ) -> Self {
        self.access_control_request_headers = Some(access_control_request_headers.into());
        self
    }
}

/// The result for the OptionObject operation.
#[derive(Debug, Default)]
pub struct OptionObjectResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl OptionObjectResult {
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

    /// The methods the matched rule allows.
    #[inline]
    pub fn access_control_allow_methods(&self) -> Option<&str> {
        self.headers.get("access-control-allow-methods")
    }

    /// The request headers the matched rule allows.
    #[inline]
    pub fn access_control_allow_headers(&self) -> Option<&str> {
        self.headers.get("access-control-allow-headers")
    }

    /// The response headers a script on the requesting origin may read.
    #[inline]
    pub fn access_control_expose_headers(&self) -> Option<&str> {
        self.headers.get("access-control-expose-headers")
    }

    /// The duration, in seconds, that the browser may cache the preflight result.
    #[inline]
    pub fn access_control_max_age(&self) -> Option<i64> {
        self.headers
            .get("access-control-max-age")
            .and_then(|value| value.parse::<i64>().ok())
    }

    /// The origin the matched rule echoes back.
    #[inline]
    pub fn access_control_allow_origin(&self) -> Option<&str> {
        self.headers.get("access-control-allow-origin")
    }
}
