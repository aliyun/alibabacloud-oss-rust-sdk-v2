//! Bucket request payment operations: who pays the request and traffic fees of a
//! bucket.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared payment shape =====

/// The container that stores the payer of a bucket, serialized as the
/// `<RequestPaymentConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RequestPaymentConfiguration {
    /// Who pays the request and traffic fees. Valid values are `BucketOwner` and
    /// `Requester`.
    #[serde(rename = "Payer", skip_serializing_if = "Option::is_none")]
    pub payer: Option<String>,
}

// ===== put_bucket_request_payment =====

/// Request for
/// [`Client::put_bucket_request_payment`](crate::client::Client::put_bucket_request_payment).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketRequestPaymentRequest { request_payment_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketRequestPaymentRequest;
///
/// let request = PutBucketRequestPaymentRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketRequestPaymentRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// The payment configuration to apply.
    pub request_payment_configuration: Option<RequestPaymentConfiguration>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketRequestPaymentRequest {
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

impl PutBucketRequestPaymentRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_request_payment_configuration(
        mut self,
        request_payment_configuration: RequestPaymentConfiguration,
    ) -> Self {
        self.request_payment_configuration = Some(request_payment_configuration);
        self
    }
}

/// The result for the PutBucketRequestPayment operation.
#[derive(Debug, Default)]
pub struct PutBucketRequestPaymentResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketRequestPaymentResult {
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

// ===== get_bucket_request_payment =====

/// Request for
/// [`Client::get_bucket_request_payment`](crate::client::Client::get_bucket_request_payment).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketRequestPaymentRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketRequestPaymentRequest;
///
/// let request = GetBucketRequestPaymentRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketRequestPaymentRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,

    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketRequestPaymentRequest {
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

impl GetBucketRequestPaymentRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetBucketRequestPayment operation.
#[derive(Debug, Default)]
pub struct GetBucketRequestPaymentResult {
    /// The container that stores the payer of the bucket.
    pub request_payment_configuration: Option<RequestPaymentConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketRequestPaymentResult {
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
