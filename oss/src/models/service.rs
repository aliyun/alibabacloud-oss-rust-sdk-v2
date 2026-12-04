//! Service-level operations: list buckets.

use crate::models::{BucketProperties, Owner, RequestCommon, ResultCommon};
use crate::utils::bucket_properties_de;
use alibabacloud_oss_sdk_rust_v2_api_model::{OssRequestModel, OssResultModel};
use serde::Deserialize;

// ===== list_buckets =====

#[derive(Debug, Default, OssRequestModel)]
pub struct ListBucketsRequest {
    /// The name of the bucket from which the list operation begins.
    #[field(type = "query")]
    pub marker: Option<String>,

    /// The maximum number of buckets that can be returned in the single query.
    /// Valid values: 1 to 1000.
    #[field(type = "query", rename = "max-keys")]
    pub max_keys: Option<i32>,

    /// The prefix that the names of returned buckets must contain.
    /// Limits the response to keys that begin with the specified prefix
    #[field(type = "query")]
    pub prefix: Option<String>,

    /// The encoding type of the content in the response. Valid value: url.
    #[field(type = "query", rename = "encoding-type")]
    pub encoding_type: Option<String>,

    /// The ID of the resource group.
    #[field(type = "header", rename = "x-oss-resource-group-id")]
    pub resource_group_id: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Deserialize, OssResultModel)]
pub struct ListBucketsResult {
    /// The prefix contained in the names of the returned bucket.
    #[serde(rename = "Prefix")]
    pub prefix: Option<String>,

    /// The name of the bucket after which the ListBuckets operation starts.
    #[serde(rename = "Marker")]
    pub marker: Option<String>,
    /// The marker filter.

    /// The maximum number of buckets that can be returned for the request.
    #[serde(rename = "MaxKeys")]
    pub max_keys: Option<i32>,

    /// Indicates whether all results are returned.
    /// true: Only part of the results are returned for the request.
    /// false: All results are returned for the request.
    #[serde(rename = "IsTruncated")]
    pub is_truncated: Option<bool>,

    /// The marker for the next ListBuckets request, which can be used to return
    /// the remaining results.
    #[serde(rename = "NextMarker")]
    pub next_marker: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    /// The container that stores information about buckets.
    #[serde(rename = "Buckets", with = "bucket_properties_de")]
    pub buckets: Vec<BucketProperties>,

    #[serde(skip)]
    pub common: ResultCommon,
}
