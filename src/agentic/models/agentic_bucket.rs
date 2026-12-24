//! Agentic bucket operations: create, delete, query and list an agentic bucket,
//! and configure its status.

use crate::Headers;
use crate::models::RequestCommon;
use crate::models::ServerSideEncryptionRule;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== create_agentic_bucket =====

/// The container that stores the configuration of the CreateAgenticBucket
/// operation, serialized as the `<CreateAgenticBucketConfiguration>` XML root
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CreateAgenticBucketConfiguration {
    /// The storage class of the agentic bucket. Valid values: Standard, IA,
    /// Archive, ColdArchive, DeepColdArchive.
    #[serde(rename = "StorageClass", skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,

    /// The data redundancy type of the agentic bucket. Valid values: LRS, ZRS.
    #[serde(rename = "DataRedundancyType", skip_serializing_if = "Option::is_none")]
    pub data_redundancy_type: Option<String>,
}

/// Request for the CreateAgenticBucket operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`CreateAgenticBucketRequest { create_agentic_bucket_configuration, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::CreateAgenticBucketRequest;
///
/// let request = CreateAgenticBucketRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct CreateAgenticBucketRequest {
    /// The short name of the agentic bucket, which the client expands to
    /// `{bucket}-{account_id}-{region}-ab-apsr`.
    pub bucket: Option<String>,
    /// The configuration carried in the XML request body.
    pub create_agentic_bucket_configuration: Option<CreateAgenticBucketConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl CreateAgenticBucketRequest {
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

impl CreateAgenticBucketRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_create_agentic_bucket_configuration(
        mut self,
        create_agentic_bucket_configuration: CreateAgenticBucketConfiguration,
    ) -> Self {
        self.create_agentic_bucket_configuration = Some(create_agentic_bucket_configuration);
        self
    }
}

/// The result for the CreateAgenticBucket operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct CreateAgenticBucketResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl CreateAgenticBucketResult {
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

// ===== delete_agentic_bucket =====

/// Request for the DeleteAgenticBucket operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`DeleteAgenticBucketRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::DeleteAgenticBucketRequest;
///
/// let request = DeleteAgenticBucketRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteAgenticBucketRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteAgenticBucketRequest {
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

impl DeleteAgenticBucketRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the DeleteAgenticBucket operation. OSS answers with an empty
/// body.
#[derive(Debug, Default)]
pub struct DeleteAgenticBucketResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl DeleteAgenticBucketResult {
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

// ===== get_agentic_bucket =====

/// The information about an agentic bucket, serialized as the
/// `<AgenticBucketInfo>` XML root element.
#[derive(Debug, Default, Deserialize)]
pub struct AgenticBucketInfo {
    /// The name of the agentic bucket, as the client expanded it.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The account ID of the agentic bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<String>,

    /// The region in which the agentic bucket is located.
    #[serde(rename = "Region")]
    pub region: Option<String>,

    /// The storage class of the agentic bucket.
    #[serde(rename = "StorageClass")]
    pub storage_class: Option<String>,

    /// The data redundancy type of the agentic bucket.
    #[serde(rename = "DataRedundancyType")]
    pub data_redundancy_type: Option<String>,

    /// The status of the agentic bucket.
    #[serde(rename = "Status")]
    pub status: Option<String>,

    /// The resource type of the agentic bucket.
    #[serde(rename = "BucketResourceType")]
    pub bucket_resource_type: Option<String>,

    /// The time when the agentic bucket was created, read back as the string the
    /// service returned.
    #[serde(rename = "CreateTime")]
    pub create_time: Option<String>,

    /// The access control list (ACL) of the agentic bucket.
    #[serde(rename = "ACL")]
    pub acl: Option<String>,

    /// The Block Public Access configuration of the agentic bucket.
    #[serde(rename = "PublicAccessBlock")]
    pub public_access_block: Option<String>,

    /// The server-side encryption rule of the agentic bucket.
    #[serde(rename = "ServerSideEncryptionRule")]
    pub server_side_encryption_rule: Option<ServerSideEncryptionRule>,

    /// The versioning state of the agentic bucket.
    #[serde(rename = "Versioning")]
    pub versioning: Option<String>,

    /// The policy of the agentic bucket, in JSON format.
    #[serde(rename = "BucketPolicy")]
    pub bucket_policy: Option<String>,
}

/// Request for the GetAgenticBucket operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`GetAgenticBucketRequest { bucket, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::GetAgenticBucketRequest;
///
/// let request = GetAgenticBucketRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetAgenticBucketRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetAgenticBucketRequest {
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

impl GetAgenticBucketRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The result for the GetAgenticBucket operation.
///
/// The XML body is the complete [`AgenticBucketInfo`] tree.
#[derive(Debug, Default)]
pub struct GetAgenticBucketResult {
    /// The information about the agentic bucket. `None` when the response
    /// carries no body.
    pub agentic_bucket_info: Option<AgenticBucketInfo>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetAgenticBucketResult {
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

// ===== put_agentic_bucket_status =====

/// The container that stores the status of an agentic bucket, serialized as the
/// `<AgenticBucketStatus>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AgenticBucketStatus {
    /// The status of the agentic bucket.
    #[serde(rename = "Status", skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Request for the PutAgenticBucketStatus operation.
///
/// Typed property fields are `pub`: construct it literally
/// (`PutAgenticBucketStatusRequest { agentic_bucket_status, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::PutAgenticBucketStatusRequest;
///
/// let request = PutAgenticBucketStatusRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutAgenticBucketStatusRequest {
    /// The short name of the agentic bucket.
    pub bucket: Option<String>,
    /// The status configuration carried in the XML request body.
    pub agentic_bucket_status: Option<AgenticBucketStatus>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutAgenticBucketStatusRequest {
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

impl PutAgenticBucketStatusRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_agentic_bucket_status(
        mut self,
        agentic_bucket_status: AgenticBucketStatus,
    ) -> Self {
        self.agentic_bucket_status = Some(agentic_bucket_status);
        self
    }
}

/// The result for the PutAgenticBucketStatus operation. OSS answers with an
/// empty body.
#[derive(Debug, Default)]
pub struct PutAgenticBucketStatusResult {
    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl PutAgenticBucketStatusResult {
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

// ===== list_agentic_buckets =====

/// The summary of one agentic bucket in a ListAgenticBuckets listing, serialized
/// as the `<AgenticBucket>` XML element.
#[derive(Debug, Default, Deserialize)]
pub struct AgenticBucketSummary {
    /// The name of the agentic bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The storage class of the agentic bucket.
    #[serde(rename = "StorageClass")]
    pub storage_class: Option<String>,

    /// The data redundancy type of the agentic bucket.
    #[serde(rename = "DataRedundancyType")]
    pub data_redundancy_type: Option<String>,

    /// The time when the agentic bucket was created, read back as the string the
    /// service returned.
    #[serde(rename = "CreateTime")]
    pub create_time: Option<String>,
}

/// Deserializes the `<AgenticBuckets>` container, which holds the repeated
/// `<AgenticBucket>` items of a listing.
mod agentic_buckets_de {
    use serde::{Deserialize, Deserializer};

    use super::AgenticBucketSummary;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Vec<AgenticBucketSummary>, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Wrapper {
            #[serde(rename = "AgenticBucket", default)]
            agentic_buckets: Vec<AgenticBucketSummary>,
        }

        Wrapper::deserialize(deserializer).map(|w| w.agentic_buckets)
    }
}

/// Request for the ListAgenticBuckets operation.
///
/// The listing is region-level and addresses no bucket; the request carries no
/// `bucket` field.
///
/// Typed property fields are `pub`: construct it literally
/// (`ListAgenticBucketsRequest { max_keys, ..Default::default() }`)
/// or assign the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::agentic::ListAgenticBucketsRequest;
///
/// let request = ListAgenticBucketsRequest::default()
///     .with_max_keys(100);
/// ```
#[derive(Default)]
pub struct ListAgenticBucketsRequest {
    /// The token from which the list operation starts. Use the
    /// `next_continuation_token` of the previous response.
    pub continuation_token: Option<String>,
    /// The maximum number of agentic buckets that can be returned.
    pub max_keys: Option<i32>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListAgenticBucketsRequest {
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

impl ListAgenticBucketsRequest {
    #[inline]
    pub fn with_continuation_token(mut self, continuation_token: impl Into<String>) -> Self {
        self.continuation_token = Some(continuation_token.into());
        self
    }

    #[inline]
    pub fn with_max_keys(mut self, max_keys: i32) -> Self {
        self.max_keys = Some(max_keys);
        self
    }
}

/// The XML wire-format body of the ListAgenticBuckets response.
///
/// Used only by the transform layer for deserialization; read the parsed values
/// through [`ListAgenticBucketsResult`].
#[derive(Debug, Default, Deserialize)]
#[serde(rename = "ListAgenticBucketsResult")]
pub struct ListAgenticBucketsResultXml {
    /// The region in which the agentic buckets are located.
    #[serde(rename = "Region")]
    pub region: Option<String>,

    /// The account ID of the agentic buckets' owner. The service returns it as a
    /// plain string here, not as an `Owner` container.
    #[serde(rename = "Owner")]
    pub owner: Option<String>,

    /// The token from which the list operation started.
    #[serde(rename = "ContinuationToken")]
    pub continuation_token: Option<String>,

    /// The token from which the next list operation starts.
    #[serde(rename = "NextContinuationToken")]
    pub next_continuation_token: Option<String>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The container that stores the listed agentic buckets.
    #[serde(rename = "AgenticBuckets", default, with = "agentic_buckets_de")]
    pub agentic_buckets: Vec<AgenticBucketSummary>,
}

/// The result for the ListAgenticBuckets operation.
///
/// The getters collapse a missing value to `""` or `false`.
#[derive(Debug, Default)]
pub struct ListAgenticBucketsResult {
    /// The region in which the agentic buckets are located.
    pub(crate) region: Option<String>,

    /// The account ID of the agentic buckets' owner.
    pub(crate) owner: Option<String>,

    /// The token from which the list operation started.
    pub(crate) continuation_token: Option<String>,

    /// The token from which the next list operation starts.
    pub(crate) next_continuation_token: Option<String>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    /// The agentic buckets owned by the account.
    pub(crate) agentic_buckets: Vec<AgenticBucketSummary>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListAgenticBucketsResult {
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

    /// The region in which the agentic buckets are located, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn region(&self) -> &str {
        self.region.as_deref().unwrap_or("")
    }

    /// The account ID of the agentic buckets' owner, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn owner(&self) -> &str {
        self.owner.as_deref().unwrap_or("")
    }

    /// The token from which the list operation started, or `""` when the server
    /// did not return one.
    #[inline]
    pub fn continuation_token(&self) -> &str {
        self.continuation_token.as_deref().unwrap_or("")
    }

    /// The token from which the next list operation starts, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn next_continuation_token(&self) -> &str {
        self.next_continuation_token.as_deref().unwrap_or("")
    }

    /// Whether the returned results are truncated, or `false` when the server did
    /// not return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The agentic buckets owned by the account.
    #[inline]
    pub fn agentic_buckets(&self) -> &Vec<AgenticBucketSummary> {
        &self.agentic_buckets
    }
}
