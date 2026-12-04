//! Object ACL operations.

use crate::models::Owner;
use crate::models::{RequestCommon, ResultCommon};
use crate::utils::acl_grant_de;
use alibabacloud_oss_sdk_rust_v2_api_model::{OssRequestModel, OssResultModel};
use serde::Deserialize;

// ===== get_object_acl =====

#[derive(Debug, Default, OssRequestModel)]
pub struct GetObjectAclRequest {
    /// The name of the bucket.
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The version ID of the source object.
    #[field(type = "query", rename = "versionId")]
    pub version_id: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Deserialize, OssResultModel)]
pub struct GetObjectAclResult {
    /// The container that stores the access control list (ACL) information
    /// about the bucket.
    #[serde(rename = "AccessControlList", with = "acl_grant_de")]
    pub acl: Option<String>,

    /// The container that stores information about the bucket owner.
    #[serde(rename = "Owner")]
    pub owner: Option<Owner>,

    /// Version of the object.
    #[serde(skip)]
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    #[serde(skip)]
    pub common: ResultCommon,
}

// ===== put_object_acl =====

#[derive(Debug, Default, OssRequestModel)]
pub struct PutObjectAclRequest {
    /// The name of the bucket containing the objects
    pub bucket: String,

    /// The name of the object.
    pub key: String,

    /// The access control list (ACL) of the object.
    /// Accepted values: public-read-write, public-read, private, default
    #[field(type = "header", rename = "x-oss-object-acl")]
    pub acl: String,

    /// The version ID of the source object.
    #[field(type = "query", rename = "versionId")]
    pub version_id: Option<String>,

    /// To indicate that the requester is aware that the request and data
    /// download will incur costs
    #[field(type = "header", rename = "x-oss-request-payer")]
    pub request_payer: Option<String>,

    pub common: RequestCommon,
}

#[derive(Debug, Default, OssResultModel)]
pub struct PutObjectAclResult {
    #[field(type = "header", rename = "x-oss-version-id")]
    pub version_id: Option<String>,

    pub common: ResultCommon,
}
