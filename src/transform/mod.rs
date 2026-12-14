//! Request/response transformation layer: `from_*` serializes a request model
//! into an [`OperationInput`](crate::OperationInput) and `to_*` deserializes an
//! [`OperationOutput`](crate::OperationOutput) into a result model. The client
//! facade only invokes; all conversion logic (header/query mapping, XML
//! serde, Content-MD5 at serialization time) lives here.
//!
//! Encoding order in `from_*`: operation defaults → the request's common
//! extension bag (`merge_common`) → typed properties. Typed properties are
//! applied last and win over the common extension. Content-MD5 is then
//! always set (computed from the serialized body, or the empty-body digest when
//! there is none), except for raw uploads (PutObject/UploadPart) and
//! GetObject/HeadObject, which never auto-add it. Content-Length is not set
//! here — the transport resolves it from the body at send time.
//!
//! Decoding in `to_*` is driven by the response: an operation percent-decodes its
//! key-bearing elements — the list bodies, and the multipart `Key` — only when the
//! service echoes `EncodingType=url`, so a caller who turns the encoding off keeps
//! the values it asked for. Header-carried values such as the symlink target are
//! handed back verbatim. Opaque tokens — version ids, upload ids — are never encoded
//! by the service and are never decoded here.

mod serde_bucket_access_monitor;
mod serde_bucket_acl;
mod serde_bucket_archive_direct_read;
mod serde_bucket_basic;
mod serde_bucket_cors;
mod serde_bucket_encryption;
mod serde_bucket_https_config;
mod serde_bucket_logging;
mod serde_bucket_policy;
mod serde_bucket_referer;
mod serde_bucket_request_payment;
mod serde_bucket_resource_group;
mod serde_bucket_tags;
mod serde_bucket_transfer_acceleration;
mod serde_bucket_versioning;
mod serde_object_acl;
mod serde_object_basic;
mod serde_object_multipart;
mod serde_object_symlink;
mod serde_object_tagging;
mod serde_public_access_block;
mod serde_region;
mod serde_service;
mod serde_utils;

pub(crate) use self::serde_bucket_access_monitor::*;
pub(crate) use self::serde_bucket_acl::*;
pub(crate) use self::serde_bucket_archive_direct_read::*;
pub(crate) use self::serde_bucket_basic::*;
pub(crate) use self::serde_bucket_cors::*;
pub(crate) use self::serde_bucket_encryption::*;
pub(crate) use self::serde_bucket_https_config::*;
pub(crate) use self::serde_bucket_logging::*;
pub(crate) use self::serde_bucket_policy::*;
pub(crate) use self::serde_bucket_referer::*;
pub(crate) use self::serde_bucket_request_payment::*;
pub(crate) use self::serde_bucket_resource_group::*;
pub(crate) use self::serde_bucket_tags::*;
pub(crate) use self::serde_bucket_transfer_acceleration::*;
pub(crate) use self::serde_bucket_versioning::*;
pub(crate) use self::serde_object_acl::*;
pub(crate) use self::serde_object_basic::*;
pub(crate) use self::serde_object_multipart::*;
pub(crate) use self::serde_object_symlink::*;
pub(crate) use self::serde_object_tagging::*;
pub(crate) use self::serde_public_access_block::*;
pub(crate) use self::serde_region::*;
pub(crate) use self::serde_service::*;
pub(crate) use self::serde_utils::*;

use std::collections::HashMap;

/// Builds a string map from literal pairs.
pub(crate) fn params<const N: usize, K: Into<String>, V: Into<String>>(
    pairs: [(K, V); N],
) -> HashMap<String, String> {
    pairs
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect()
}
