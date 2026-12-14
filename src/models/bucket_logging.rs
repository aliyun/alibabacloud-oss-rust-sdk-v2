//! Bucket logging operations: access log collection configuration and the custom
//! fields of real-time logs.

use super::RequestCommon;
use crate::Headers;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== shared logging shapes =====

/// The container that stores the information about access log collection,
/// serialized as the `<LoggingEnabled>` XML element.
///
/// This element is present only while logging is enabled.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LoggingEnabled {
    /// The bucket that stores access logs.
    #[serde(rename = "TargetBucket", skip_serializing_if = "Option::is_none")]
    pub target_bucket: Option<String>,

    /// The prefix of the log objects. This parameter can be left empty.
    #[serde(rename = "TargetPrefix", skip_serializing_if = "Option::is_none")]
    pub target_prefix: Option<String>,

    /// The role used for logging operations.
    #[serde(rename = "LoggingRole", skip_serializing_if = "Option::is_none")]
    pub logging_role: Option<String>,
}

/// The container that stores the access logging configuration of a bucket,
/// serialized as the `<BucketLoggingStatus>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct BucketLoggingStatus {
    /// The container that stores the access logging information. This element is
    /// returned if logging is enabled and is not returned if logging is disabled.
    /// A bucket that never enabled logging answers with the element left empty, so
    /// the target is what tells the two states apart.
    #[serde(rename = "LoggingEnabled", skip_serializing_if = "Option::is_none")]
    pub logging_enabled: Option<LoggingEnabled>,
}

// ===== put_bucket_logging =====

/// Request for [`Client::put_bucket_logging`](crate::client::Client::put_bucket_logging).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutBucketLoggingRequest { bucket_logging_status, ..Default::default() }`) or
/// assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
#[derive(Default)]
pub struct PutBucketLoggingRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The logging configuration to apply.
    pub bucket_logging_status: Option<BucketLoggingStatus>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketLoggingRequest {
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

/// The result for the PutBucketLogging operation.
#[derive(Debug, Default)]
pub struct PutBucketLoggingResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutBucketLoggingResult {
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

// ===== get_bucket_logging =====

/// Request for [`Client::get_bucket_logging`](crate::client::Client::get_bucket_logging).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetBucketLoggingRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
#[derive(Default)]
pub struct GetBucketLoggingRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketLoggingRequest {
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

/// The result for the GetBucketLogging operation.
#[derive(Debug, Default)]
pub struct GetBucketLoggingResult {
    /// The container that stores the logging state read back from the bucket.
    /// `None` when the response carries no body; within it, a `logging_enabled`
    /// without a target means logging is disabled.
    pub bucket_logging_status: Option<BucketLoggingStatus>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketLoggingResult {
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

// ===== delete_bucket_logging =====

/// Request for [`Client::delete_bucket_logging`](crate::client::Client::delete_bucket_logging).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteBucketLoggingRequest { bucket, ..Default::default() }`) or assign the
/// fields directly; reach new OSS features through `set_header`/`set_parameter`.
#[derive(Default)]
pub struct DeleteBucketLoggingRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketLoggingRequest {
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

/// The result for the DeleteBucketLogging operation.
#[derive(Debug, Default)]
pub struct DeleteBucketLoggingResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteBucketLoggingResult {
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

// ===== shared log field shapes =====

/// The container that stores the configurations of custom request headers,
/// serialized as the `<HeaderSet>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LoggingHeaderSet {
    /// The list of the custom request headers.
    #[serde(rename = "header", default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<String>,
}

/// The container that stores the configurations of custom URL parameters,
/// serialized as the `<ParamSet>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct LoggingParamSet {
    /// The list of the custom URL parameters.
    #[serde(rename = "parameter", default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<String>,
}

/// The container that stores the field configurations of real-time logs,
/// serialized as the `<UserDefinedLogFieldsConfiguration>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct UserDefinedLogFieldsConfiguration {
    /// The container that stores the configurations of custom request headers.
    #[serde(rename = "HeaderSet", skip_serializing_if = "Option::is_none")]
    pub header_set: Option<LoggingHeaderSet>,

    /// The container that stores the configurations of custom URL parameters.
    #[serde(rename = "ParamSet", skip_serializing_if = "Option::is_none")]
    pub param_set: Option<LoggingParamSet>,
}

// ===== put_user_defined_log_fields_config =====

/// Request for [`Client::put_user_defined_log_fields_config`](crate::client::Client::put_user_defined_log_fields_config).
///
/// Typed property fields are `pub`: construct it literally
/// (`PutUserDefinedLogFieldsConfigRequest { user_defined_log_fields_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
#[derive(Default)]
pub struct PutUserDefinedLogFieldsConfigRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The container that stores the specified log configurations.
    pub user_defined_log_fields_configuration: Option<UserDefinedLogFieldsConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutUserDefinedLogFieldsConfigRequest {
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

/// The result for the PutUserDefinedLogFieldsConfig operation.
#[derive(Debug, Default)]
pub struct PutUserDefinedLogFieldsConfigResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutUserDefinedLogFieldsConfigResult {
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

// ===== get_user_defined_log_fields_config =====

/// Request for [`Client::get_user_defined_log_fields_config`](crate::client::Client::get_user_defined_log_fields_config).
///
/// Typed property fields are `pub`: construct it literally
/// (`GetUserDefinedLogFieldsConfigRequest { bucket, ..Default::default() }`) or
/// assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
#[derive(Default)]
pub struct GetUserDefinedLogFieldsConfigRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetUserDefinedLogFieldsConfigRequest {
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

/// The result for the GetUserDefinedLogFieldsConfig operation.
#[derive(Debug, Default)]
pub struct GetUserDefinedLogFieldsConfigResult {
    /// The container for the user-defined logging configuration read back from the
    /// bucket. `None` when the response carries no body.
    pub user_defined_log_fields_configuration: Option<UserDefinedLogFieldsConfiguration>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetUserDefinedLogFieldsConfigResult {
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

// ===== delete_user_defined_log_fields_config =====

/// Request for [`Client::delete_user_defined_log_fields_config`](crate::client::Client::delete_user_defined_log_fields_config).
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteUserDefinedLogFieldsConfigRequest { bucket, ..Default::default() }`) or
/// assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
#[derive(Default)]
pub struct DeleteUserDefinedLogFieldsConfigRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteUserDefinedLogFieldsConfigRequest {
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

/// The result for the DeleteUserDefinedLogFieldsConfig operation.
#[derive(Debug, Default)]
pub struct DeleteUserDefinedLogFieldsConfigResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteUserDefinedLogFieldsConfigResult {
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
