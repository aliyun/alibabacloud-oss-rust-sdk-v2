//! Bucket basic operations: create/delete bucket, bucket info, object listing.

use crate::models::ObjectProperties;
use crate::models::{RequestCommon, ResultCommon};
use crate::utils::{acl_grant_de, option_time_rfc3339_serde};
use alibabacloud_oss_sdk_rust_v2_api_model::{OssRequestModel, OssResultModel};
use serde::{Deserialize, Serialize};
use std::time::SystemTime;

// ===== Shared bucket shapes =====

#[derive(Debug, Default, Deserialize)]
pub struct BucketProperties {
    /// The name of the bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The data center in which the bucket is located.
    #[serde(rename = "Location")]
    pub location: Option<String>,

    /// The time when the bucket was created. Format:
    /// yyyy-mm-ddThh:mm:ss.timezone.
    #[serde(rename = "CreationDate", with = "option_time_rfc3339_serde")]
    pub creation_date: Option<SystemTime>,

    /// The storage class of the bucket. Valid values:
    /// Standard, IA, Archive, ColdArchive, and DeepColdArchive.
    #[serde(rename = "StorageClass")]
    pub storage_class: Option<String>,

    /// The public endpoint used to access the bucket over the Internet.
    #[serde(rename = "ExtranetEndpoint")]
    pub extranet_endpoint: Option<String>,

    /// The internal endpoint that is used to access the bucket from ECS
    /// instances that reside in the same region as the bucket.
    #[serde(rename = "IntranetEndpoint")]
    pub intranet_endpoint: Option<String>,

    /// The region in which the bucket is located.
    #[serde(rename = "Region")]
    pub region: Option<String>,

    /// The ID of the resource group to which the bucket belongs.
    #[serde(rename = "ResourceGroupId")]
    pub resource_group_id: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
pub struct BucketInfo {
    /// Indicates whether access tracking is enabled for the bucket.
    #[serde(rename = "AccessMonitor")]
    pub access_monitor: Option<String>,

    /// The time when the bucket is created. The time is in UTC.
    #[serde(rename = "CreationDate", with = "option_time_rfc3339_serde", default)]
    pub creation_date: Option<SystemTime>,

    /// Indicates whether cross-region replication (CRR) is enabled for the
    /// bucket.
    #[serde(rename = "CrossRegionReplication")]
    pub cross_region_replication: Option<String>,

    /// The disaster recovery type of the bucket.
    #[serde(rename = "DataRedundancyType")]
    pub data_redundancy_type: Option<String>,

    /// The public endpoint that is used to access the bucket over the Internet.
    #[serde(rename = "ExtranetEndpoint")]
    pub extranet_endpoint: Option<String>,

    /// The internal endpoint that is used to access the bucket from Elastic
    #[serde(rename = "IntranetEndpoint")]
    pub intranet_endpoint: Option<String>,

    /// The region in which the bucket is located.
    #[serde(rename = "Location")]
    pub location: Option<String>,

    /// The name of the bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The ID of the resource group to which the bucket belongs.
    #[serde(rename = "ResourceGroupId")]
    pub resource_group_id: Option<String>,

    /// The storage class of the bucket.
    #[serde(rename = "StorageClass")]
    pub storage_class: Option<String>,

    /// Indicates whether transfer acceleration is enabled for the bucket.
    #[serde(rename = "TransferAcceleration")]
    pub transfer_acceleration: Option<String>,

    /// The container that stores the information about the bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    /// The container that stores the access control list (ACL) information
    /// about the bucket.
    #[serde(rename = "AccessControlList", with = "acl_grant_de")]
    pub acl: Option<String>,

    /// The container that stores the server-side encryption method.
    #[serde(rename = "ServerSideEncryptionRule")]
    pub sse_rule: SSERule,

    /// The container that stores the logs.
    #[serde(rename = "BucketPolicy")]
    pub bucket_policy: BucketPolicy,

    /// Indicates whether versioning is enabled for the bucket.
    #[serde(rename = "Versioning")]
    pub versioning: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Owner {
    /// The ID of the bucket owner.
    #[serde(rename = "ID")]
    pub id: Option<String>,

    /// The name of the bucket owner.
    #[serde(rename = "DisplayName")]
    pub display_name: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SSERule {
    /// The customer master key (CMK) ID in use. A valid value is returned only
    /// if you set SSEAlgorithm to KMS and specify the CMK ID. In other
    /// cases, an empty value is returned.
    #[serde(rename = "KMSMasterKeyID")]
    pub kms_master_key_id: Option<String>,

    /// The server-side encryption method that is used by default.
    #[serde(rename = "SSEAlgorithm")]
    pub sse_algorithm: Option<String>,

    /// Object's encryption algorithm. If this element is not included in the
    /// response, it indicates that the object is using the AES256
    /// encryption algorithm. This option is only valid if the SSEAlgorithm
    /// value is KMS.
    #[serde(rename = "KMSDataEncryption")]
    pub kms_data_encryption: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BucketPolicy {
    /// The name of the bucket that stores the logs.
    #[serde(rename = "LogBucket")]
    pub log_bucket: Option<String>,

    /// The directory in which logs are stored.
    #[serde(rename = "LogPrefix")]
    pub log_prefix: Option<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CommonPrefix {
    #[serde(rename = "Prefix")]
    pub prefix: String,
}

// ===== create_bucket =====

#[derive(Debug, Default, OssRequestModel)]
pub struct CreateBucketRequest {
    /// The name of the bucket to create.
    pub bucket: String,

    /// The ACL for the bucket.
    #[field(type = "header", rename = "x-oss-acl")]
    pub acl: Option<String>,

    /// The storage class for the bucket.
    #[field(type = "header", rename = "x-oss-storage-class")]
    pub storage_class: String,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct CreateBucketResult {
    /// Common result fields
    pub common: ResultCommon,
}

// ===== delete_bucket =====

#[derive(Debug, Default, OssRequestModel)]
pub struct DeleteBucketRequest {
    /// The name of the bucket to delete.
    pub bucket: String,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct DeleteBucketResult {
    /// Common result fields
    pub common: ResultCommon,
}

// ===== get_bucket_info =====

#[derive(Debug, Default, OssRequestModel)]
pub struct GetBucketInfoRequest {
    /// The name of the bucket containing the objects
    pub bucket: String,

    pub common: RequestCommon,
}

impl GetBucketInfoRequest {
    pub fn new(bucket: &str) -> Self {
        Self {
            bucket: bucket.to_string(),
            ..Default::default()
        }
    }
}

#[derive(Debug, Deserialize, OssResultModel)]
pub struct GetBucketInfoResult {
    #[serde(rename = "Bucket")]
    pub bucket_info: BucketInfo,

    #[serde(skip)]
    pub common: ResultCommon,
}

// ===== list_objects_v2 =====

#[derive(Debug, Default, OssRequestModel)]
pub struct ListObjectsV2Request {
    /// The name of the bucket containing the objects.
    pub bucket: String,

    /// The character that is used to group objects by name. If you specify the
    /// delimiter parameter in the request, the response contains the
    /// CommonPrefixes parameter. The objects whose names contain the same
    /// string from the prefix to the next occurrence of the delimiter are
    /// grouped as a single result element in CommonPrefixes.
    #[field(type = "query")]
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
    #[field(type = "query", rename = "start-after")]
    pub start_after: Option<String>,

    /// The token from which the ListObjectsV2 (GetBucketV2) operation must
    /// start. You can obtain the token from the NextContinuationToken
    /// parameter in the ListObjectsV2 (GetBucketV2) response.
    #[field(type = "query", rename = "continuation-token")]
    pub continuation_token: Option<String>,

    /// The maximum number of objects that you want to return. If the list
    /// operation cannot be complete at a time because the max-keys
    /// parameter is specified, the NextMarker element is included in the
    /// response as the marker for the next list operation.
    #[field(type = "query", rename = "max-keys")]
    pub max_keys: Option<i32>,

    /// The prefix that the names of the returned objects must contain.
    #[field(type = "query")]
    pub prefix: Option<String>,

    /// The encoding type of the content in the response. Valid value: url.
    #[field(type = "query", rename = "encoding-type")]
    pub encoding_type: Option<String>,

    /// Specifies whether to include information about the object owner in the
    /// response.
    #[field(type = "query", rename = "fetch-owner")]
    pub fetch_owner: Option<bool>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs.
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Deserialize, OssResultModel)]
pub struct ListObjectsV2Result {
    /// The name of the bucket.
    #[serde(rename = "Name")]
    pub name: Option<String>,

    /// The prefix contained in the returned object names.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// If the StartAfter parameter is specified in the request, the response
    /// contains the StartAfter parameter.
    #[serde(rename = "StartAfter")]
    pub start_after: Option<String>,

    /// The maximum number of returned objects in the response.
    #[serde(rename = "MaxKeys")]
    pub max_keys: i32,

    /// The character that is used to group objects by name.
    #[serde(rename = "Delimiter")]
    pub delimiter: Option<String>,

    /// Indicates whether the returned results are truncated.
    /// true indicates that not all results are returned this time.
    /// false indicates that all results are returned this time.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: bool,

    /// If the ContinuationToken parameter is specified in the request, the
    /// response contains the ContinuationToken parameter.
    #[serde(rename = "ContinuationToken")]
    pub continuation_token: Option<String>,

    /// The name of the object from which the next ListObjectsV2 (GetBucketV2)
    /// operation starts. The NextContinuationToken value is used as the
    /// ContinuationToken value to query subsequent results.
    #[serde(rename = "NextContinuationToken")]
    pub next_continuation_token: Option<String>,

    /// The encoding type of the content in the response.
    #[serde(rename = "EncodingType")]
    pub encoding_type: Option<String>,

    /// The container that stores the metadata of the returned objects.
    #[serde(rename = "Contents", default)]
    pub contents: Vec<ObjectProperties>,

    /// If the Delimiter parameter is specified in the request, the response
    /// contains the CommonPrefixes element.
    #[serde(rename = "CommonPrefixes", default)]
    pub common_prefixes: Vec<CommonPrefix>,

    /// The number of objects returned for this request. If Delimiter is
    /// specified, KeyCount is the sum of the values of Key and CommonPrefixes.
    #[serde(rename = "KeyCount")]
    pub key_count: Option<i32>,

    #[serde(skip)]
    pub common: ResultCommon,
}
