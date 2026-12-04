//! Bucket ACL operations.

use super::Owner;
use crate::models::{RequestCommon, ResultCommon};
use crate::utils::acl_grant_de;
use alibabacloud_oss_sdk_rust_v2_api_model::{OssRequestModel, OssResultModel};
use serde::Deserialize;

// ===== get_bucket_acl =====

#[derive(Debug, Default, OssRequestModel)]
pub struct GetBucketAclRequest {
    /// The name of the bucket containing the objects
    pub bucket: String,

    pub common: RequestCommon,
}

impl GetBucketAclRequest {
    pub fn new(bucket: &str) -> Self {
        Self {
            bucket: bucket.to_string(),
            ..Default::default()
        }
    }
}

#[derive(Debug, Deserialize, OssResultModel)]
pub struct GetBucketAclResult {
    /// The container that stores the access control list (ACL) information
    /// about the bucket.
    #[serde(rename = "AccessControlList", with = "acl_grant_de")]
    pub acl: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    #[serde(skip)]
    pub common: ResultCommon,
}

// ===== put_bucket_acl =====

#[derive(Debug, Default, OssRequestModel)]
pub struct PutBucketAclRequest {
    /// The name of the bucket containing the objects
    pub bucket: String,

    /// The access control list (ACL) of the object.
    /// Possible value: public-read-write, public-read, private
    #[field(type = "header", rename = "x-oss-acl")]
    pub bucket_acl_type: String,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct PutBucketAclResult {
    pub common: ResultCommon,
}

impl PutBucketAclRequest {
    pub fn new(bucket: &str, bucket_acl_type: &str) -> Self {
        Self {
            bucket: bucket.to_string(),
            bucket_acl_type: bucket_acl_type.to_string(),
            ..Default::default()
        }
    }
}
