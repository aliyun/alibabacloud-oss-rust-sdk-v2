//! Serde for the agentic operations: `from_*` serializes a request model into an
//! [`OperationInput`](crate::OperationInput) and `to_*` deserializes an
//! [`OperationOutput`](crate::OperationOutput) into a result model.
//!
//! Every agentic operation carries its sub-resources in the query with an empty value —
//! `agenticBucket` first, then the one the operation owns — and names them in the
//! `SubResource` operation metadata.
//!
//! The mapping is the one the rest of the SDK uses: operation defaults first, then the
//! common extension bag, then the typed properties, and `Content-MD5` last.

mod agentic_bucket;
mod agentic_bucket_acl;
mod agentic_bucket_encryption;
mod agentic_bucket_policy;
mod agentic_bucket_public_access_block;
mod agentic_bucket_quota;
mod agentic_bucket_space;
mod agentic_bucket_versioning;

pub(crate) use agentic_bucket::*;
pub(crate) use agentic_bucket_acl::*;
pub(crate) use agentic_bucket_encryption::*;
pub(crate) use agentic_bucket_policy::*;
pub(crate) use agentic_bucket_public_access_block::*;
pub(crate) use agentic_bucket_quota::*;
pub(crate) use agentic_bucket_space::*;
pub(crate) use agentic_bucket_versioning::*;

use std::collections::HashMap;
use std::sync::Arc;

use crate::{Headers, OperationInput};

/// The sub-resource that marks a request as addressing an agentic bucket.
const AGENTIC_BUCKET: &str = "agenticBucket";

/// Builds the operation input of an agentic operation: the sub-resources as empty query
/// parameters, the same list in the `SubResource` metadata, and the operation default
/// headers, which the common extension bag overrides and the typed properties override
/// again.
pub(crate) fn agentic_input(
    op_name: &str,
    method: http::Method,
    bucket: Option<String>,
    sub_resources: &[&str],
    content_type: &str,
) -> OperationInput {
    let mut names = Vec::with_capacity(sub_resources.len() + 1);
    let mut parameters = HashMap::with_capacity(sub_resources.len() + 1);
    names.push(AGENTIC_BUCKET.to_string());
    parameters.insert(AGENTIC_BUCKET.to_string(), String::new());
    for name in sub_resources {
        names.push((*name).to_string());
        parameters.insert((*name).to_string(), String::new());
    }

    let mut input = OperationInput {
        op_name: op_name.to_string(),
        method,
        bucket,
        parameters,
        headers: Headers::from_iter([("Content-Type", content_type)]),
        ..Default::default()
    };
    input.op_metadata.set("SubResource", Arc::new(names));

    input
}
