//! Bucket basic operations: create/delete bucket, bucket info, object listing.

use super::RequestCommon;
use crate::Headers;
use crate::models::ObjectProperties;
use crate::utils::option_time_rfc3339_serde;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ===== Shared bucket shapes =====

/// The properties of a bucket, serialized as the `<Bucket>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct BucketProperties {
    /// The name of the bucket.
    #[serde(rename = "Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// The data center in which the bucket is located.
    #[serde(rename = "Location", skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    /// The time when the bucket is created. The time is in UTC.
    #[serde(
        rename = "CreationDate",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub creation_date: Option<DateTime<Utc>>,

    /// The storage class of the bucket.
    #[serde(rename = "StorageClass", skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,

    /// The public endpoint used to access the bucket over the Internet.
    #[serde(rename = "ExtranetEndpoint", skip_serializing_if = "Option::is_none")]
    pub extranet_endpoint: Option<String>,

    /// The internal endpoint used to access the bucket from ECS instances.
    #[serde(rename = "IntranetEndpoint", skip_serializing_if = "Option::is_none")]
    pub intranet_endpoint: Option<String>,

    /// The region in which the bucket is located.
    #[serde(rename = "Region", skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    /// The ID of the resource group to which the bucket belongs.
    #[serde(rename = "ResourceGroupId", skip_serializing_if = "Option::is_none")]
    pub resource_group_id: Option<String>,
}

/// The container that stores the bucket information, serialized as the
/// `<Bucket>` XML element inside a `<BucketInfo>` response.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct BucketInfo {
    /// Indicates whether access tracking is enabled for the bucket.
    #[serde(rename = "AccessMonitor", skip_serializing_if = "Option::is_none")]
    pub access_monitor: Option<String>,

    /// The time when the bucket is created. The time is in UTC.
    #[serde(
        rename = "CreationDate",
        with = "option_time_rfc3339_serde",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub creation_date: Option<DateTime<Utc>>,

    /// Indicates whether cross-region replication (CRR) is enabled for the bucket.
    #[serde(
        rename = "CrossRegionReplication",
        skip_serializing_if = "Option::is_none"
    )]
    pub cross_region_replication: Option<String>,

    /// The disaster recovery type of the bucket.
    #[serde(rename = "DataRedundancyType", skip_serializing_if = "Option::is_none")]
    pub data_redundancy_type: Option<String>,

    /// The public endpoint used to access the bucket over the Internet.
    #[serde(rename = "ExtranetEndpoint", skip_serializing_if = "Option::is_none")]
    pub extranet_endpoint: Option<String>,

    /// The internal endpoint used to access the bucket from Elastic.
    #[serde(rename = "IntranetEndpoint", skip_serializing_if = "Option::is_none")]
    pub intranet_endpoint: Option<String>,

    /// The region in which the bucket is located.
    #[serde(rename = "Location", skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,

    /// The name of the bucket.
    #[serde(rename = "Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// The description of the bucket.
    #[serde(rename = "Comment", skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,

    /// The ID of the resource group to which the bucket belongs.
    #[serde(rename = "ResourceGroupId", skip_serializing_if = "Option::is_none")]
    pub resource_group_id: Option<String>,

    /// The storage class of the bucket.
    #[serde(rename = "StorageClass", skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,

    /// Indicates whether transfer acceleration is enabled for the bucket.
    #[serde(
        rename = "TransferAcceleration",
        skip_serializing_if = "Option::is_none"
    )]
    pub transfer_acceleration: Option<String>,

    /// The container that stores the information about the bucket owner.
    #[serde(rename = "Owner", skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,

    /// The container that stores the access control list (ACL) information.
    #[serde(rename = "AccessControlList", skip_serializing_if = "Option::is_none")]
    pub access_control_list: Option<AccessControlList>,

    /// Indicates whether block public access is enabled for the bucket.
    #[serde(rename = "BlockPublicAccess", skip_serializing_if = "Option::is_none")]
    pub block_public_access: Option<bool>,

    /// The container that stores the server-side encryption method.
    #[serde(
        rename = "ServerSideEncryptionRule",
        skip_serializing_if = "Option::is_none"
    )]
    pub sse_rule: Option<SSERule>,

    /// The container that stores the logs.
    #[serde(rename = "BucketPolicy", skip_serializing_if = "Option::is_none")]
    pub bucket_policy: Option<BucketPolicy>,

    /// Indicates whether versioning is enabled for the bucket.
    #[serde(rename = "Versioning", skip_serializing_if = "Option::is_none")]
    pub versioning: Option<String>,

    /// The resource type of the bucket.
    #[serde(rename = "BucketResourceType", skip_serializing_if = "Option::is_none")]
    pub bucket_resource_type: Option<String>,

    /// The agentic bucket name of the bucket.
    #[serde(rename = "AgenticBucketName", skip_serializing_if = "Option::is_none")]
    pub agentic_bucket_name: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Owner {
    /// The ID of the bucket owner.
    #[serde(rename = "ID", skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// The name of the bucket owner.
    #[serde(rename = "DisplayName", skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

/// The container that stores the ACL information, serialized as the
/// `<AccessControlList>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AccessControlList {
    /// The ACL of the bucket or object.
    #[serde(rename = "Grant", skip_serializing_if = "Option::is_none")]
    pub grant: Option<String>,
}

/// The container that stores the ACL policy, serialized as the
/// `<AccessControlPolicy>` XML root element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct AccessControlPolicy {
    /// The container that stores information about the owner.
    #[serde(rename = "Owner", skip_serializing_if = "Option::is_none")]
    pub owner: Option<Owner>,

    /// The container that stores the ACL information.
    #[serde(rename = "AccessControlList", skip_serializing_if = "Option::is_none")]
    pub access_control_list: Option<AccessControlList>,
}

/// The server-side encryption configurations of a bucket, serialized as the
/// `<ServerSideEncryptionRule>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SSERule {
    /// The customer master key (CMK) ID in use. A valid value is returned only
    /// if you set SSEAlgorithm to KMS and specify the CMK ID. In other cases,
    /// an empty value is returned.
    #[serde(rename = "KMSMasterKeyID", skip_serializing_if = "Option::is_none")]
    pub kms_master_key_id: Option<String>,

    /// The server-side encryption method that is used by default.
    #[serde(rename = "SSEAlgorithm", skip_serializing_if = "Option::is_none")]
    pub sse_algorithm: Option<String>,

    /// Object's encryption algorithm. If this element is not included in the
    /// response, it indicates that the object is using the AES256 encryption
    /// algorithm. This option is only valid if the SSEAlgorithm value is KMS.
    #[serde(rename = "KMSDataEncryption", skip_serializing_if = "Option::is_none")]
    pub kms_data_encryption: Option<String>,
}

/// The log configurations of a bucket, serialized as the `<BucketPolicy>` XML
/// element.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BucketPolicy {
    /// The name of the bucket that stores the logs.
    #[serde(rename = "LogBucket", skip_serializing_if = "Option::is_none")]
    pub log_bucket: Option<String>,

    /// The directory in which logs are stored.
    #[serde(rename = "LogPrefix", skip_serializing_if = "Option::is_none")]
    pub log_prefix: Option<String>,
}

/// The container that stores a common prefix, serialized as the
/// `<CommonPrefixes>` XML element.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CommonPrefix {
    /// The prefix contained in the names of the returned objects.
    #[serde(rename = "Prefix", skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

// ===== create_bucket =====

/// The configuration body of a [`PutBucketRequest`], serialized as the
/// `<CreateBucketConfiguration>` XML element.
#[derive(Debug, Default, Serialize)]
pub struct CreateBucketConfiguration {
    /// The storage class of the bucket.
    #[serde(rename = "StorageClass", skip_serializing_if = "Option::is_none")]
    pub storage_class: Option<String>,
    /// The data redundancy type of the bucket. Valid values: LRS, ZRS.
    #[serde(rename = "DataRedundancyType", skip_serializing_if = "Option::is_none")]
    pub data_redundancy_type: Option<String>,
}

/// Request for [`Client::put_bucket`](crate::client::Client::put_bucket).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally (`PutBucketRequest { bucket, ..Default::default() }`) or assign
/// the fields directly; reach new OSS features through `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::PutBucketRequest;
///
/// let request = PutBucketRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct PutBucketRequest {
    /// The name of the bucket to create.
    pub bucket: Option<String>,
    /// The ACL for the bucket.
    pub acl: Option<String>,
    /// The resource group the bucket is created in, which is sent in the
    /// `x-oss-resource-group-id` header. Without the header the bucket lands in the
    /// default resource group of the account, and that group is what
    /// [`Client::put_bucket_resource_group`](crate::client::Client::put_bucket_resource_group)
    /// moves an existing bucket to. The service prechecks the value, so an ID the account
    /// cannot use — including the `rg-default-id` placeholder some siblings document — is
    /// refused with `ResourceGroupIdPreCheckError`, and an empty one with `InvalidArgument`.
    /// An Anywhere Bucket takes no resource group at all.
    pub resource_group_id: Option<String>,
    /// Creates the bucket as a bucket space of this agentic bucket, which is sent in the
    /// `x-oss-agentic-bucket` header. Set it to the parent's full physical name,
    /// `{bucket}-{account_id}-{region}-ab-apsr`, and not to the short name.
    pub agentic_bucket: Option<String>,
    /// The bucket configuration carried in the XML request body. When `None`,
    /// no body is sent.
    pub create_bucket_configuration: Option<CreateBucketConfiguration>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl PutBucketRequest {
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

impl PutBucketRequest {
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

    #[inline]
    pub fn with_resource_group_id(mut self, resource_group_id: impl Into<String>) -> Self {
        self.resource_group_id = Some(resource_group_id.into());
        self
    }

    #[inline]
    pub fn with_agentic_bucket(mut self, agentic_bucket: impl Into<String>) -> Self {
        self.agentic_bucket = Some(agentic_bucket.into());
        self
    }

    #[inline]
    pub fn with_create_bucket_configuration(
        mut self,
        create_bucket_configuration: CreateBucketConfiguration,
    ) -> Self {
        self.create_bucket_configuration = Some(create_bucket_configuration);
        self
    }
}

#[derive(Debug, Default)]
pub struct PutBucketResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl PutBucketResult {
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

// ===== delete_bucket =====

/// Request for [`Client::delete_bucket`](crate::client::Client::delete_bucket).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::DeleteBucketRequest;
///
/// let request = DeleteBucketRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct DeleteBucketRequest {
    /// The name of the bucket to delete.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl DeleteBucketRequest {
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

impl DeleteBucketRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

#[derive(Debug, Default)]
pub struct DeleteBucketResult {
    pub(crate) status: i32,
    pub(crate) headers: Headers,
}

impl DeleteBucketResult {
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

// ===== get_bucket_info =====

/// Request for [`Client::get_bucket_info`](crate::client::Client::get_bucket_info).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::GetBucketInfoRequest;
///
/// let request = GetBucketInfoRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct GetBucketInfoRequest {
    /// The name of the bucket containing the objects.
    pub bucket: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl GetBucketInfoRequest {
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

impl GetBucketInfoRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }
}

/// The XML wire-format body of the GetBucketInfo response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`GetBucketInfoResult`].
#[derive(Debug, Default, Deserialize)]
pub struct GetBucketInfoResultXml {
    /// The container that stores the information about the bucket.
    #[serde(rename = "Bucket")]
    pub bucket_info: Option<BucketInfo>,
}

/// The result for the GetBucketInfo operation.
///
/// The XML body is the complete [`BucketInfo`] tree. Read the struct members directly.
#[derive(Debug, Default)]
pub struct GetBucketInfoResult {
    /// The container that stores the information about the bucket. `None` when
    /// the response carries no bucket information.
    pub bucket_info: Option<BucketInfo>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl GetBucketInfoResult {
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

// ===== list_objects_v2 =====

/// Request for [`Client::list_objects_v2`](crate::client::Client::list_objects_v2).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ListObjectsV2Request;
///
/// let request = ListObjectsV2Request::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct ListObjectsV2Request {
    /// The name of the bucket containing the objects.
    pub bucket: Option<String>,
    /// The character that is used to group objects by name. If you specify the
    /// delimiter parameter in the request, the response contains the
    /// CommonPrefixes parameter. The objects whose names contain the same
    /// string from the prefix to the next occurrence of the delimiter are
    /// grouped as a single result element in CommonPrefixes.
    pub delimiter: Option<String>,
    /// The name of the object after which the ListObjectsV2 (GetBucketV2)
    /// operation starts. The objects are returned in alphabetical order of
    /// their names. The start-after parameter is used to list the returned
    /// objects by page. The value of the parameter must be less than 1,024
    /// bytes in length. Even if the specified start-after value does not
    /// exist during a conditional query, the ListObjectsV2 (GetBucketV2)
    /// operation starts from the object whose name is alphabetically greater
    /// than the start-after value. By default, this parameter is left
    /// empty.
    pub start_after: Option<String>,
    /// The token from which the ListObjectsV2 (GetBucketV2) operation must
    /// start. You can obtain the token from the NextContinuationToken
    /// parameter in the ListObjectsV2 (GetBucketV2) response.
    pub continuation_token: Option<String>,
    /// The maximum number of objects that you want to return. If the list
    /// operation cannot be complete at a time because the max-keys
    /// parameter is specified, the NextMarker element is included in the
    /// response as the marker for the next list operation.
    pub max_keys: Option<i32>,
    /// The prefix that the names of the returned objects must contain.
    pub prefix: Option<String>,
    /// The encoding type of the content in the response. Valid value: url.
    pub encoding_type: Option<String>,
    /// Specifies whether to include information about the object owner in the
    /// response.
    pub fetch_owner: Option<bool>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListObjectsV2Request {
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

impl ListObjectsV2Request {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.delimiter = Some(delimiter.into());
        self
    }

    #[inline]
    pub fn with_start_after(mut self, start_after: impl Into<String>) -> Self {
        self.start_after = Some(start_after.into());
        self
    }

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

    #[inline]
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }

    #[inline]
    pub fn with_fetch_owner(mut self, fetch_owner: bool) -> Self {
        self.fetch_owner = Some(fetch_owner);
        self
    }
}

/// The XML wire-format body of the ListObjectsV2 (GetBucketV2) response.
///
/// Used only by the transform layer for deserialization; read the parsed
/// values through [`ListObjectsV2Result`].
#[derive(Debug, Default, Deserialize)]
pub struct ListObjectsV2ResultXml {
    /// The name of the bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The prefix contained in the returned object names.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// If the StartAfter parameter is specified in the request.
    #[serde(rename = "StartAfter")]
    pub start_after: Option<String>,

    /// The maximum number of returned objects in the response.
    #[serde(rename = "MaxKeys")]
    pub max_keys: Option<i32>,

    /// The character that is used to group objects by name.
    #[serde(rename = "Delimiter")]
    pub delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// If the ContinuationToken parameter is specified in the request.
    #[serde(rename = "ContinuationToken")]
    pub continuation_token: Option<String>,

    /// The token from which the next ListObjectsV2 operation starts.
    #[serde(rename = "NextContinuationToken")]
    pub next_continuation_token: Option<String>,

    /// The encoding type of the content in the response.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The container that stores the metadata of the returned objects.
    #[serde(rename = "Contents", default)]
    pub contents: Vec<ObjectProperties>,

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// The number of objects returned for this request.
    #[serde(rename = "KeyCount")]
    pub key_count: Option<i32>,
}

/// The result for the ListObjectsV2 (GetBucketV2) operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListObjectsV2Result {
    /// The name of the bucket.
    pub(crate) name: Option<String>,

    /// The prefix contained in the returned object names.
    pub(crate) prefix: Option<String>,

    /// If the StartAfter parameter is specified in the request.
    pub(crate) start_after: Option<String>,

    /// The maximum number of returned objects in the response.
    pub(crate) max_keys: Option<i32>,

    /// The character that is used to group objects by name.
    pub(crate) delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    /// If the ContinuationToken parameter is specified in the request.
    pub(crate) continuation_token: Option<String>,

    /// The token from which the next ListObjectsV2 operation starts.
    pub(crate) next_continuation_token: Option<String>,

    /// The encoding type of the content in the response.
    pub(crate) encoding_type: Option<String>,

    /// The container that stores the metadata of the returned objects.
    pub(crate) contents: Vec<ObjectProperties>,

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    pub(crate) common_prefixes: Vec<CommonPrefix>,

    /// The number of objects returned for this request.
    pub(crate) key_count: Option<i32>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListObjectsV2Result {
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

    /// The name of the bucket, or `""` when the server did not return one.
    #[inline]
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }

    /// The prefix contained in the returned object names, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or("")
    }

    /// The StartAfter parameter specified in the request, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn start_after(&self) -> &str {
        self.start_after.as_deref().unwrap_or("")
    }

    /// The maximum number of returned objects in the response, or `-1` when the
    /// server did not return one.
    #[inline]
    pub fn max_keys(&self) -> i32 {
        self.max_keys.unwrap_or(-1)
    }

    /// The character used to group objects by name, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn delimiter(&self) -> &str {
        self.delimiter.as_deref().unwrap_or("")
    }

    /// Whether the returned results are truncated, or `false` when the server
    /// did not return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The ContinuationToken parameter specified in the request, or `""` when
    /// the server did not return one.
    #[inline]
    pub fn continuation_token(&self) -> &str {
        self.continuation_token.as_deref().unwrap_or("")
    }

    /// The token from which the next ListObjectsV2 operation starts, or `""`
    /// when the server did not return one.
    #[inline]
    pub fn next_continuation_token(&self) -> &str {
        self.next_continuation_token.as_deref().unwrap_or("")
    }

    /// The encoding type of the content in the response, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }

    /// The container that stores the metadata of the returned objects.
    #[inline]
    pub fn contents(&self) -> &Vec<ObjectProperties> {
        &self.contents
    }

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    #[inline]
    pub fn common_prefixes(&self) -> &Vec<CommonPrefix> {
        &self.common_prefixes
    }

    /// The number of objects returned for this request, or `-1` when the server
    /// did not return one.
    #[inline]
    pub fn key_count(&self) -> i32 {
        self.key_count.unwrap_or(-1)
    }
}

// ===== list_objects =====

/// Request for [`Client::list_objects`](crate::client::Client::list_objects).
///
/// Typed property fields plus a [`RequestCommon`] extension bag. Construct it
/// literally or assign the fields directly; reach new OSS features through
/// `set_header`/`set_parameter`.
///
/// Chain the setters to build a request:
///
/// ```
/// use alibabacloud_oss_v2::models::ListObjectsRequest;
///
/// let request = ListObjectsRequest::default()
///     .with_bucket("example-bucket");
/// ```
#[derive(Default)]
pub struct ListObjectsRequest {
    /// The name of the bucket.
    pub bucket: Option<String>,
    /// The character that is used to group objects by name. If you specify the
    /// delimiter parameter in the request, the response contains the
    /// CommonPrefixes parameter. The objects whose names contain the same
    /// string from the prefix to the next occurrence of the delimiter are
    /// grouped as a single result element in CommonPrefixes.
    pub delimiter: Option<String>,
    /// The name of the object after which the ListObjects (GetBucket) operation
    /// begins. Objects whose names are alphabetically after the marker value are
    /// returned, and the parameter is used to list the returned objects by page.
    /// The value of the parameter must be less than 1,024 bytes in length. Even
    /// if the specified marker value does not exist during a conditional query,
    /// the ListObjects (GetBucket) operation starts from the object whose name is
    /// alphabetically greater than the marker value. By default, this parameter
    /// is left empty.
    pub marker: Option<String>,
    /// The maximum number of objects that you want to return. If the list
    /// operation cannot be complete at a time because the max-keys parameter is
    /// specified, the NextMarker element is included in the response as the
    /// marker for the next list operation. Valid values: 1 to 999. Default value:
    /// 100.
    pub max_keys: Option<i32>,
    /// The prefix that the names of the returned objects must contain. The value
    /// of prefix can be up to 1,024 bytes in length. If you specify prefix, the
    /// names of the returned objects contain the prefix.
    pub prefix: Option<String>,
    /// The encoding type of the content in the response. Valid value: url. The
    /// values of Delimiter, Marker, Prefix, NextMarker, and Key are UTF-8
    /// encoded, so specify encoding-type to encode them when they contain a
    /// control character that XML 1.0 does not support.
    pub encoding_type: Option<String>,
    /// Common extension bag (custom headers / query parameters).
    pub common: RequestCommon,
}

impl ListObjectsRequest {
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

impl ListObjectsRequest {
    #[inline]
    pub fn with_bucket(mut self, bucket: impl Into<String>) -> Self {
        self.bucket = Some(bucket.into());
        self
    }

    #[inline]
    pub fn with_delimiter(mut self, delimiter: impl Into<String>) -> Self {
        self.delimiter = Some(delimiter.into());
        self
    }

    #[inline]
    pub fn with_marker(mut self, marker: impl Into<String>) -> Self {
        self.marker = Some(marker.into());
        self
    }

    #[inline]
    pub fn with_max_keys(mut self, max_keys: i32) -> Self {
        self.max_keys = Some(max_keys);
        self
    }

    #[inline]
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    #[inline]
    pub fn with_encoding_type(mut self, encoding_type: impl Into<String>) -> Self {
        self.encoding_type = Some(encoding_type.into());
        self
    }
}

/// The XML wire-format body of the ListObjects (GetBucket) response.
///
/// Used only by the transform layer for deserialization; read the parsed values
/// through [`ListObjectsResult`].
#[derive(Debug, Default, Deserialize)]
pub struct ListObjectsResultXml {
    /// The name of the bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The prefix contained in the returned object names.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// The Marker parameter specified in the request.
    #[serde(rename = "Marker")]
    pub marker: Option<String>,

    /// The marker from which the next ListObjects operation starts.
    #[serde(rename = "NextMarker")]
    pub next_marker: Option<String>,

    /// The maximum number of returned objects in the response.
    #[serde(rename = "MaxKeys")]
    pub max_keys: Option<i32>,

    /// The character that is used to group objects by name.
    #[serde(rename = "Delimiter")]
    pub delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The encoding type of the content in the response.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The container that stores the metadata of the returned objects.
    #[serde(rename = "Contents", default)]
    pub contents: Vec<ObjectProperties>,

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,
}

/// The result for the ListObjects (GetBucket) operation.
///
/// The getters collapse a missing value to `""`, `-1` or `false`.
#[derive(Debug, Default)]
pub struct ListObjectsResult {
    /// The name of the bucket.
    pub(crate) name: Option<String>,

    /// The prefix contained in the returned object names.
    pub(crate) prefix: Option<String>,

    /// The Marker parameter specified in the request.
    pub(crate) marker: Option<String>,

    /// The marker from which the next ListObjects operation starts.
    pub(crate) next_marker: Option<String>,

    /// The maximum number of returned objects in the response.
    pub(crate) max_keys: Option<i32>,

    /// The character that is used to group objects by name.
    pub(crate) delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    pub(crate) is_truncated: Option<bool>,

    /// The encoding type of the content in the response.
    pub(crate) encoding_type: Option<String>,

    /// The container that stores the metadata of the returned objects.
    pub(crate) contents: Vec<ObjectProperties>,

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    pub(crate) common_prefixes: Vec<CommonPrefix>,

    pub(crate) status: i32,

    pub(crate) headers: Headers,
}

impl ListObjectsResult {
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

    /// The name of the bucket, or `""` when the server did not return one.
    #[inline]
    pub fn name(&self) -> &str {
        self.name.as_deref().unwrap_or("")
    }

    /// The prefix contained in the returned object names, or `""` when the
    /// server did not return one.
    #[inline]
    pub fn prefix(&self) -> &str {
        self.prefix.as_deref().unwrap_or("")
    }

    /// The Marker parameter specified in the request, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn marker(&self) -> &str {
        self.marker.as_deref().unwrap_or("")
    }

    /// The marker from which the next ListObjects operation starts, or `""` when
    /// the server did not return one.
    #[inline]
    pub fn next_marker(&self) -> &str {
        self.next_marker.as_deref().unwrap_or("")
    }

    /// The maximum number of returned objects in the response, or `-1` when the
    /// server did not return one.
    #[inline]
    pub fn max_keys(&self) -> i32 {
        self.max_keys.unwrap_or(-1)
    }

    /// The character used to group objects by name, or `""` when the server did
    /// not return one.
    #[inline]
    pub fn delimiter(&self) -> &str {
        self.delimiter.as_deref().unwrap_or("")
    }

    /// Whether the returned results are truncated, or `false` when the server did
    /// not return the flag.
    #[inline]
    pub fn is_truncated(&self) -> bool {
        self.is_truncated.unwrap_or(false)
    }

    /// The encoding type of the content in the response, or `""` when the server
    /// did not return one.
    #[inline]
    pub fn encoding_type(&self) -> &str {
        self.encoding_type.as_deref().unwrap_or("")
    }

    /// The container that stores the metadata of the returned objects.
    #[inline]
    pub fn contents(&self) -> &Vec<ObjectProperties> {
        &self.contents
    }

    /// If the Delimiter parameter is specified, the CommonPrefixes element.
    #[inline]
    pub fn common_prefixes(&self) -> &Vec<CommonPrefix> {
        &self.common_prefixes
    }
}
