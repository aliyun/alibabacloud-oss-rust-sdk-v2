//! Shared serde helpers.
//!
//! Requests carry typed property fields plus a `RequestCommon` extension bag.
//! The transform moves the common bag onto the operation defaults first, then
//! encodes the typed fields over them (typed properties win), and fills result
//! status/headers.

use std::collections::HashMap;

use bytes::Bytes;

use crate::models::RequestCommon;
use crate::utils::{url_decode, url_encode};
use crate::{
    Headers, OperationInput, OperationOutput, ResponseBody, new_err_param_invalid,
    new_err_param_required,
};

/// Merges the request's common extension bag onto the operation defaults.
/// Called BEFORE the typed fields are encoded, so typed properties win over the
/// common extension (which in turn wins over SDK defaults). Header names are
/// normalized to lowercase by `Headers::insert` (case-insensitive); query
/// parameter keys are copied verbatim (case-sensitive).
pub(crate) fn merge_common(input: &mut OperationInput, common: &RequestCommon) {
    for (k, v) in &common.headers {
        input.headers.insert(k.as_str(), v.as_str());
    }
    for (k, v) in &common.parameters {
        input.parameters.insert(k.clone(), v.clone());
    }
}

/// Fills the result status/headers from the operation output, taking the
/// headers.
#[inline]
pub(crate) fn fill_common(status: &mut i32, headers: &mut Headers, output: &mut OperationOutput) {
    *status = output.status;
    *headers = std::mem::take(&mut output.headers);
}

/// Takes the body bytes of a response the transport completed.
#[inline]
pub(crate) fn take_buffered_body(output: &mut OperationOutput) -> Bytes {
    let body = std::mem::take(&mut output.body);
    debug_assert!(!body.is_stream(), "the response was left streamed");
    match body {
        ResponseBody::Buffered(bytes) => bytes,
        ResponseBody::Stream(_) => Bytes::new(),
    }
}

/// Requires a string-valued property to be present and non-empty.
pub(crate) fn require_non_empty(
    field: &str,
    value: &Option<String>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match value {
        Some(v) if !v.is_empty() => Ok(()),
        _ => Err(new_err_param_required(field)),
    }
}

/// Requires an integer-valued property to be present and strictly positive.
pub(crate) fn require_positive(
    field: &str,
    value: Option<i32>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match value {
        Some(v) if v > 0 => Ok(()),
        Some(_) => Err(new_err_param_invalid(field)),
        None => Err(new_err_param_required(field)),
    }
}

/// Requires an integer-valued property to be present and not negative. Zero is
/// allowed, which is what the first append of an object asks for.
pub(crate) fn require_non_negative(
    field: &str,
    value: Option<i64>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    match value {
        Some(v) if v >= 0 => Ok(()),
        Some(_) => Err(new_err_param_invalid(field)),
        None => Err(new_err_param_required(field)),
    }
}

/// Builds the `x-oss-copy-source` header value from the split source fields:
/// `/<source_bucket or bucket>/<url-encoded source_key>[?versionId=<id>]`. The
/// source key is URL-encoded including `/`.
pub(crate) fn encode_copy_source(
    bucket: &str,
    source_bucket: Option<&str>,
    source_key: &str,
    source_version_id: Option<&str>,
) -> String {
    let bucket_name = source_bucket.filter(|s| !s.is_empty()).unwrap_or(bucket);
    let mut source = format!("/{}/{}", bucket_name, url_encode(source_key));
    if let Some(v) = source_version_id.filter(|s| !s.is_empty()) {
        source.push_str("?versionId=");
        source.push_str(v);
    }
    source
}

/// Merges user-defined metadata onto the input as `x-oss-meta-*` headers.
pub(crate) fn merge_metadata(input: &mut OperationInput, metadata: &HashMap<String, String>) {
    for (k, v) in metadata {
        input
            .headers
            .insert(format!("x-oss-meta-{}", k), v.as_str());
    }
}

/// Tells whether the response reports its key-bearing elements as percent-encoded.
/// The list operations ask for `encoding-type=url`, and the service echoes the
/// encoding it actually applied, so the decode is driven by that echo rather than
/// by what the request asked for: a caller who overrides the parameter gets the
/// raw values back, and decoding them would corrupt a key holding a literal `%`.
pub(crate) fn is_url_encoding(encoding_type: &str) -> bool {
    encoding_type.eq_ignore_ascii_case("url")
}

/// Percent-decodes every present field in place, leaving the absent ones alone.
pub(crate) fn decode_url_fields(fields: &mut [&mut Option<String>]) {
    for value in fields.iter_mut().filter_map(|field| field.as_mut()) {
        *value = url_decode(value).into_owned();
    }
}
