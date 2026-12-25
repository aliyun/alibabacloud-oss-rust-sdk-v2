//! Serde for object basic operations.

use super::{
    decode_url_fields, encode_copy_source, fill_common, is_url_encoding, merge_common,
    merge_metadata, params, require_non_empty, require_non_negative, take_buffered_body,
};
use crate::models::ToWire;
use crate::models::{
    AppendObjectRequest, AppendObjectResult, AsyncProcessObjectRequest, AsyncProcessObjectResult,
    CleanRestoredObjectRequest, CleanRestoredObjectResult, CopyObjectRequest, CopyObjectResult,
    CopyObjectResultXml, Delete, DeleteMultipleObjectsRequest, DeleteMultipleObjectsResult,
    DeleteMultipleObjectsResultXml, DeleteObjectRequest, DeleteObjectResult, GetObjectMetaRequest,
    GetObjectMetaResult, GetObjectRequest, GetObjectResult, HeadObjectRequest, HeadObjectResult,
    ProcessObjectRequest, ProcessObjectResult, PutObjectRequest, PutObjectResult,
    RestoreObjectRequest, RestoreObjectResult, SealAppendObjectRequest, SealAppendObjectResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5, xml_escape, xml_escape_key};
use crate::{Headers, OperationInput, OperationOutput, RequestBody};

pub(crate) fn from_put_object(
    request: &PutObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "PutObject".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        body: request.body.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.cache_control {
        input.headers.insert("Cache-Control", v);
    }
    if let Some(v) = &request.content_disposition {
        input.headers.insert("Content-Disposition", v);
    }
    if let Some(v) = &request.content_encoding {
        input.headers.insert("Content-Encoding", v);
    }
    if let Some(v) = &request.content_length {
        input.headers.insert("Content-Length", v.to_wire());
    }
    if let Some(v) = &request.content_md5 {
        input.headers.insert("Content-MD5", v);
    }
    if let Some(v) = &request.content_type {
        input.headers.insert("Content-Type", v);
    }
    if let Some(v) = &request.expires {
        input.headers.insert("Expires", v);
    }
    if let Some(v) = &request.forbid_overwrite {
        input.headers.insert("x-oss-forbid-overwrite", v);
    }
    if let Some(v) = &request.server_side_encryption {
        input.headers.insert("x-oss-server-side-encryption", v);
    }
    if let Some(v) = &request.server_side_data_encryption {
        input.headers.insert("x-oss-server-side-data-encryption", v);
    }
    if let Some(v) = &request.server_side_encryption_key_id {
        input
            .headers
            .insert("x-oss-server-side-encryption-key-id", v);
    }
    if let Some(v) = &request.tagging {
        input.headers.insert("x-oss-tagging", v);
    }
    if let Some(v) = &request.callback {
        input.headers.insert("x-oss-callback", v);
    }
    if let Some(v) = &request.callback_var {
        input.headers.insert("x-oss-callback-var", v);
    }
    if let Some(v) = &request.traffic_limit {
        input.headers.insert("x-oss-traffic-limit", v.to_wire());
    }
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.storage_class {
        input.headers.insert("x-oss-storage-class", v);
    }
    merge_metadata(&mut input, &request.metadata);

    // PutObject carries the caller's data as its body.
    input
        .op_metadata
        .set(crate::OPM_STREAM_REQUEST, std::sync::Arc::new(true));

    Ok(input)
}

pub(crate) fn to_put_object(
    mut output: OperationOutput,
) -> Result<PutObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let body = take_buffered_body(&mut output);
    let mut result = PutObjectResult {
        callback_result: if body.is_empty() {
            None
        } else {
            Some(String::from_utf8_lossy(&body).into_owned())
        },
        ..Default::default()
    };
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_object(
    request: &GetObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "GetObject".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.if_match {
        input.headers.insert("If-Match", v);
    }
    if let Some(v) = &request.if_none_match {
        input.headers.insert("If-None-Match", v);
    }
    if let Some(v) = &request.if_modified_since {
        input.headers.insert("If-Modified-Since", v);
    }
    if let Some(v) = &request.if_unmodified_since {
        input.headers.insert("If-Unmodified-Since", v);
    }
    if let Some(v) = &request.range {
        input.headers.insert("Range", v);
    }
    if let Some(v) = &request.range_behavior {
        input.headers.insert("x-oss-range-behavior", v);
    }
    if let Some(v) = &request.traffic_limit {
        input.headers.insert("x-oss-traffic-limit", v.to_wire());
    }
    if let Some(v) = &request.response_cache_control {
        input
            .parameters
            .insert("response-cache-control".to_string(), v.clone());
    }
    if let Some(v) = &request.response_content_disposition {
        input
            .parameters
            .insert("response-content-disposition".to_string(), v.clone());
    }
    if let Some(v) = &request.response_content_encoding {
        input
            .parameters
            .insert("response-content-encoding".to_string(), v.clone());
    }
    if let Some(v) = &request.response_content_language {
        input
            .parameters
            .insert("response-content-language".to_string(), v.clone());
    }
    if let Some(v) = &request.response_content_type {
        input
            .parameters
            .insert("response-content-type".to_string(), v.clone());
    }
    if let Some(v) = &request.response_expires {
        input
            .parameters
            .insert("response-expires".to_string(), v.clone());
    }
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }
    if let Some(v) = &request.process {
        input
            .parameters
            .insert("x-oss-process".to_string(), v.clone());
    }

    // GetObject hands the body to the caller as a stream.
    input
        .op_metadata
        .set(crate::OPM_STREAM_RESPONSE, std::sync::Arc::new(true));

    Ok(input)
}

pub(crate) fn to_get_object(
    mut output: OperationOutput,
) -> Result<GetObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetObjectResult {
        body: std::mem::take(&mut output.body)
            .into_body_stream()
            .unwrap_or_default(),
        ..Default::default()
    };
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_head_object(
    request: &HeadObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "HeadObject".to_string(),
        method: http::Method::HEAD,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.if_match {
        input.headers.insert("If-Match", v);
    }
    if let Some(v) = &request.if_none_match {
        input.headers.insert("If-None-Match", v);
    }
    if let Some(v) = &request.if_modified_since {
        input.headers.insert("If-Modified-Since", v);
    }
    if let Some(v) = &request.if_unmodified_since {
        input.headers.insert("If-Unmodified-Since", v);
    }
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }

    Ok(input)
}

pub(crate) fn to_head_object(
    mut output: OperationOutput,
) -> Result<HeadObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = HeadObjectResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_delete_object(
    request: &DeleteObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "DeleteObject".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_object(
    mut output: OperationOutput,
) -> Result<DeleteObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteObjectResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_copy_object(
    request: &CopyObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("source_key", &request.source_key)?;
    let mut input = OperationInput {
        op_name: "CopyObject".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.forbid_overwrite {
        input.headers.insert("x-oss-forbid-overwrite", v);
    }
    if let Some(v) = &request.copy_source_if_match {
        input.headers.insert("x-oss-copy-source-if-match", v);
    }
    if let Some(v) = &request.copy_source_if_none_match {
        input.headers.insert("x-oss-copy-source-if-none-match", v);
    }
    if let Some(v) = &request.copy_source_if_unmodified_since {
        input
            .headers
            .insert("x-oss-copy-source-if-unmodified-since", v);
    }
    if let Some(v) = &request.copy_source_if_modified_since {
        input
            .headers
            .insert("x-oss-copy-source-if-modified-since", v);
    }
    if let Some(v) = &request.metadata_directive {
        input.headers.insert("x-oss-metadata-directive", v);
    }
    if let Some(v) = &request.server_side_encryption {
        input.headers.insert("x-oss-server-side-encryption", v);
    }
    if let Some(v) = &request.server_side_encryption_key_id {
        input
            .headers
            .insert("x-oss-server-side-encryption-key-id", v);
    }
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.storage_class {
        input.headers.insert("x-oss-storage-class", v);
    }
    if let Some(v) = &request.tagging {
        input.headers.insert("x-oss-tagging", v);
    }
    if let Some(v) = &request.tagging_directive {
        input.headers.insert("x-oss-tagging-directive", v);
    }
    merge_metadata(&mut input, &request.metadata);
    // Build x-oss-copy-source from the split source fields. The source key is
    // percent-encoded including '/', so a name holding a header-hostile character
    // still resolves to the object the caller named, and an empty source_bucket
    // falls back to the destination bucket.
    let source = encode_copy_source(
        input.bucket.as_deref().unwrap_or(""),
        request.source_bucket.as_deref(),
        request.source_key.as_deref().unwrap_or_default(),
        request.source_version_id.as_deref(),
    );
    input.headers.insert("x-oss-copy-source", source);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_copy_object(
    mut output: OperationOutput,
) -> Result<CopyObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = CopyObjectResult::default();

    // Parse the XML response body if it exists; the getters prefer the XML
    // values and fall back to the response headers.
    let body_bytes = take_buffered_body(&mut output);
    let body_data = String::from_utf8_lossy(&body_bytes);
    if !body_data.trim().is_empty() {
        result.xml_body = quick_xml::de::from_str::<CopyObjectResultXml>(&body_data).ok();
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

/// Builds the `<Delete>` body, escaping keys by hand because they may hold
/// characters that XML 1.0 forbids.
fn to_delete_xml(delete: &Delete) -> String {
    let mut body = String::from("<Delete>");

    for object in &delete.objects {
        body.push_str("<Object><Key>");
        body.push_str(&xml_escape_key(&object.key));
        body.push_str("</Key>");
        if let Some(version_id) = &object.version_id {
            body.push_str("<VersionId>");
            body.push_str(&xml_escape(version_id));
            body.push_str("</VersionId>");
        }
        body.push_str("</Object>");
    }

    if let Some(quiet) = delete.quiet {
        body.push_str(if quiet {
            "<Quiet>true</Quiet>"
        } else {
            "<Quiet>false</Quiet>"
        });
    }

    body.push_str("</Delete>");
    body
}

pub(crate) fn from_delete_multiple_objects(
    request: &DeleteMultipleObjectsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteMultipleObjects".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        parameters: params([("delete", ""), ("encoding-type", "url")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), v.clone());
    }

    // The `<Delete>` configuration is the XML body, sent only when present.
    // Content-MD5 is computed from the serialized body, or the empty-body digest
    // when there is none; inserted last so it always wins.
    let content_md5 = if let Some(delete) = &request.delete {
        let xml_body = to_delete_xml(delete);
        let md5 = calc_content_md5(xml_body.as_bytes());
        input.body = Some(RequestBody::from_string(xml_body));
        md5
    } else {
        EMPTY_CONTENT_MD5.to_string()
    };
    input.headers.insert("Content-MD5", content_md5);

    Ok(input)
}

pub(crate) fn to_delete_multiple_objects(
    mut output: OperationOutput,
) -> Result<DeleteMultipleObjectsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    // In quiet mode the service returns an empty body.
    let mut result = if data_str.trim().is_empty() {
        DeleteMultipleObjectsResult::default()
    } else {
        let xml: DeleteMultipleObjectsResultXml = quick_xml::de::from_str(&data_str)?;
        DeleteMultipleObjectsResult {
            deleted_objects: xml.deleted_objects,
            encoding_type: xml.encoding_type,
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // Decode only when the service echoes the url encoding it applied; the quiet
    // mode body carries nothing to decode.
    if is_url_encoding(result.encoding_type()) {
        let mut keys: Vec<&mut Option<String>> = result
            .deleted_objects
            .iter_mut()
            .map(|deleted| &mut deleted.key)
            .collect();
        decode_url_fields(&mut keys);
    }

    Ok(result)
}

pub(crate) fn from_get_object_meta(
    request: &GetObjectMetaRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "GetObjectMeta".to_string(),
        method: http::Method::HEAD,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("objectMeta", "")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_object_meta(
    mut output: OperationOutput,
) -> Result<GetObjectMetaResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetObjectMetaResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_append_object(
    request: &AppendObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_negative("position", request.position)?;
    let mut input = OperationInput {
        op_name: "AppendObject".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        body: request.body.clone(),
        parameters: params([("append", "")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.position {
        input.parameters.insert("position".to_string(), v.to_wire());
    }
    if let Some(v) = &request.cache_control {
        input.headers.insert("Cache-Control", v);
    }
    if let Some(v) = &request.content_disposition {
        input.headers.insert("Content-Disposition", v);
    }
    if let Some(v) = &request.content_encoding {
        input.headers.insert("Content-Encoding", v);
    }
    if let Some(v) = &request.content_length {
        input.headers.insert("Content-Length", v.to_wire());
    }
    if let Some(v) = &request.content_md5 {
        input.headers.insert("Content-MD5", v);
    }
    if let Some(v) = &request.content_type {
        input.headers.insert("Content-Type", v);
    }
    if let Some(v) = &request.expires {
        input.headers.insert("Expires", v);
    }
    if let Some(v) = &request.forbid_overwrite {
        input.headers.insert("x-oss-forbid-overwrite", v);
    }
    if let Some(v) = &request.server_side_encryption {
        input.headers.insert("x-oss-server-side-encryption", v);
    }
    if let Some(v) = &request.server_side_data_encryption {
        input.headers.insert("x-oss-server-side-data-encryption", v);
    }
    if let Some(v) = &request.server_side_encryption_key_id {
        input
            .headers
            .insert("x-oss-server-side-encryption-key-id", v);
    }
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.storage_class {
        input.headers.insert("x-oss-storage-class", v);
    }
    if let Some(v) = &request.tagging {
        input.headers.insert("x-oss-tagging", v);
    }
    if let Some(v) = &request.traffic_limit {
        input.headers.insert("x-oss-traffic-limit", v.to_wire());
    }
    merge_metadata(&mut input, &request.metadata);

    // AppendObject carries the caller's data as its body.
    input
        .op_metadata
        .set(crate::OPM_STREAM_REQUEST, std::sync::Arc::new(true));

    Ok(input)
}

pub(crate) fn to_append_object(
    mut output: OperationOutput,
) -> Result<AppendObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = AppendObjectResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_seal_append_object(
    request: &SealAppendObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_negative("position", request.position)?;
    let mut input = OperationInput {
        op_name: "SealAppendObject".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("seal", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.position {
        input.parameters.insert("position".to_string(), v.to_wire());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_seal_append_object(
    mut output: OperationOutput,
) -> Result<SealAppendObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = SealAppendObjectResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_restore_object(
    request: &RestoreObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "RestoreObject".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("restore", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }

    // The restoration task settings are the XML body, sent only when present.
    // Content-MD5 is computed from the serialized body, or the empty-body digest
    // when there is none; inserted last so it always wins.
    let content_md5 = if let Some(restore) = &request.restore_request {
        let xml_body = quick_xml::se::to_string_with_root("RestoreRequest", &restore)?;
        let md5 = calc_content_md5(xml_body.as_bytes());
        input.body = Some(RequestBody::from_string(xml_body));
        md5
    } else {
        EMPTY_CONTENT_MD5.to_string()
    };
    input.headers.insert("Content-MD5", content_md5);

    Ok(input)
}

pub(crate) fn to_restore_object(
    mut output: OperationOutput,
) -> Result<RestoreObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = RestoreObjectResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_clean_restored_object(
    request: &CleanRestoredObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "CleanRestoredObject".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("cleanRestoredObject", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_clean_restored_object(
    mut output: OperationOutput,
) -> Result<CleanRestoredObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = CleanRestoredObjectResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_process_object(
    request: &ProcessObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("process", &request.process)?;
    let mut input = OperationInput {
        op_name: "ProcessObject".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("x-oss-process", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    // The instruction is repeated as a form-style body, and the digest covers that body.
    if let Some(v) = &request.process {
        let body = format!("x-oss-process={}", v);
        input
            .headers
            .insert("Content-MD5", calc_content_md5(body.as_bytes()));
        input.body = Some(RequestBody::from_string(body));
    }

    Ok(input)
}

pub(crate) fn to_process_object(
    mut output: OperationOutput,
) -> Result<ProcessObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let body = String::from_utf8_lossy(&take_buffered_body(&mut output)).into_owned();
    let mut result = ProcessObjectResult {
        body,
        ..Default::default()
    };
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_async_process_object(
    request: &AsyncProcessObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("process", &request.process)?;
    let mut input = OperationInput {
        op_name: "AsyncProcessObject".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("x-oss-async-process", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.process {
        let body = format!("x-oss-async-process={}", v);
        input
            .headers
            .insert("Content-MD5", calc_content_md5(body.as_bytes()));
        input.body = Some(RequestBody::from_string(body));
    }

    Ok(input)
}

pub(crate) fn to_async_process_object(
    mut output: OperationOutput,
) -> Result<AsyncProcessObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    let body = String::from_utf8_lossy(&take_buffered_body(&mut output)).into_owned();
    let mut result = AsyncProcessObjectResult {
        body,
        ..Default::default()
    };
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Delete, JobParameters, ObjectIdentifier, RestoreRequest};
    use bytes::Bytes;
    use chrono::DateTime;
    use futures_util::StreamExt;
    use std::collections::HashMap;

    fn output_with_headers<const N: usize>(pairs: [(&str, &str); N]) -> OperationOutput {
        OperationOutput {
            status: 200,
            headers: Headers::from_iter(pairs),
            ..Default::default()
        }
    }

    fn output_with_body(body: &'static str) -> OperationOutput {
        OperationOutput {
            status: 200,
            body: crate::ResponseBody::Buffered(Bytes::from(body)),
            ..Default::default()
        }
    }

    async fn drain_input_body(input: &OperationInput) -> Vec<u8> {
        let mut stream = input.body.as_ref().unwrap().span_source();
        let mut data = Vec::new();
        while let Some(chunk) = stream.next().await {
            data.extend_from_slice(&chunk.unwrap());
        }
        data
    }

    // ===== put_object =====

    #[test]
    fn from_put_object_maps_all_fields() {
        let request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            cache_control: Some("no-cache".to_string()),
            content_disposition: Some("attachment".to_string()),
            content_encoding: Some("gzip".to_string()),
            content_length: Some(1024),
            content_md5: Some("md5".to_string()),
            content_type: Some("text/plain".to_string()),
            expires: Some("Expires".to_string()),
            forbid_overwrite: Some("true".to_string()),
            server_side_encryption: Some("AES256".to_string()),
            server_side_data_encryption: Some("SM4".to_string()),
            server_side_encryption_key_id: Some("key-id".to_string()),
            object_acl: Some("private".to_string()),
            storage_class: Some("IA".to_string()),
            tagging: Some("a=b".to_string()),
            callback: Some("callback".to_string()),
            callback_var: Some("callback-var".to_string()),
            traffic_limit: Some(245760),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            body: Some(RequestBody::from_string("hello")),
            ..Default::default()
        };

        let input = from_put_object(&request).unwrap();
        assert_eq!(input.op_name, "PutObject");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.key.as_deref(), Some("key"));
        assert_eq!(input.headers.get("Cache-Control"), Some("no-cache"));
        assert_eq!(input.headers.get("Content-Disposition"), Some("attachment"));
        assert_eq!(input.headers.get("Content-Encoding"), Some("gzip"));
        assert_eq!(input.headers.get("Content-Length"), Some("1024"));
        assert_eq!(input.headers.get("Content-MD5"), Some("md5"));
        assert_eq!(input.headers.get("Content-Type"), Some("text/plain"));
        assert_eq!(input.headers.get("Expires"), Some("Expires"));
        assert_eq!(input.headers.get("x-oss-forbid-overwrite"), Some("true"));
        assert_eq!(
            input.headers.get("x-oss-server-side-encryption"),
            Some("AES256")
        );
        assert_eq!(
            input.headers.get("x-oss-server-side-data-encryption"),
            Some("SM4")
        );
        assert_eq!(
            input.headers.get("x-oss-server-side-encryption-key-id"),
            Some("key-id")
        );
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
        assert_eq!(input.headers.get("x-oss-storage-class"), Some("IA"));
        assert_eq!(input.headers.get("x-oss-tagging"), Some("a=b"));
        assert_eq!(input.headers.get("x-oss-callback"), Some("callback"));
        assert_eq!(
            input.headers.get("x-oss-callback-var"),
            Some("callback-var")
        );
        assert_eq!(input.headers.get("x-oss-traffic-limit"), Some("245760"));
        assert_eq!(input.headers.get("x-oss-meta-author"), Some("alice"));
        assert!(input.parameters.is_empty());
    }

    #[test]
    fn from_put_object_borrows_request_and_is_repeatable() {
        let mut request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            content_type: Some("text/plain".to_string()),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            body: Some(RequestBody::from_string("hello")),
            ..Default::default()
        };
        request.set_header("x-oss-extra", "1");
        request.set_parameter("versionId", "v1");

        let first = from_put_object(&request).unwrap();
        let second = from_put_object(&request).unwrap();

        // The request is intact after both calls.
        assert_eq!(request.bucket.as_deref(), Some("bucket"));
        assert_eq!(request.key.as_deref(), Some("key"));
        assert_eq!(request.content_type.as_deref(), Some("text/plain"));
        assert_eq!(
            request.metadata.get("author").map(String::as_str),
            Some("alice")
        );
        assert_eq!(
            request.get_headers().get("x-oss-extra").map(String::as_str),
            Some("1")
        );
        assert_eq!(
            request
                .get_parameters()
                .get("versionId")
                .map(String::as_str),
            Some("v1")
        );
        assert!(request.body.is_some());

        // Both calls produce the same wire input.
        assert_eq!(first.headers, second.headers);
        assert_eq!(first.parameters, second.parameters);
        assert_eq!(first.bucket, second.bucket);
        assert_eq!(first.key, second.key);
        assert_eq!(first.headers.get("x-oss-extra"), Some("1"));
        assert_eq!(
            first.parameters.get("versionId").map(String::as_str),
            Some("v1")
        );

        // The body handle is shared by all three owners.
        assert_eq!(
            std::sync::Arc::strong_count(request.body.as_ref().unwrap()),
            3
        );
    }

    #[test]
    fn from_put_object_skips_unset_fields() {
        let request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            body: Some(RequestBody::from_string("hello")),
            ..Default::default()
        };

        let input = from_put_object(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-object-acl"), None);
        assert_eq!(input.headers.get("x-oss-storage-class"), None);
        assert_eq!(input.headers.get("Content-Type"), None);
    }

    #[test]
    fn from_put_object_typed_overrides_common_content_type() {
        let mut request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            content_type: Some("text/plain".to_string()),
            ..Default::default()
        };
        // Common is applied first; the typed content_type wins for the same
        // header. Common-only parameters still pass through.
        request.set_header("Content-Type", "application/json");
        request.set_parameter("x-oss-extra", "1");

        let input = from_put_object(&request).unwrap();
        assert_eq!(input.headers.get("Content-Type"), Some("text/plain"));
        assert_eq!(
            input.parameters.get("x-oss-extra").map(String::as_str),
            Some("1")
        );
    }

    #[test]
    fn from_put_object_typed_overrides_common_case_insensitive() {
        let mut request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            object_acl: Some("private".to_string()),
            ..Default::default()
        };
        // Different case, but header names normalize at merge time. Common is
        // applied first, then the typed property wins.
        request.set_header("x-oss-object-acl", "public-read");

        let input = from_put_object(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
    }

    #[test]
    fn to_put_object_reads_headers() {
        let output = output_with_headers([
            ("Content-Md5", "md5-value"),
            ("ETag", "\"etag\""),
            ("x-oss-hash-crc64ecma", "1234567890"),
            ("x-oss-version-id", "version-1"),
        ]);

        let result = to_put_object(output).unwrap();
        assert_eq!(result.content_md5(), "md5-value");
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.hash_crc64(), "1234567890");
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.status, 200);
        assert_eq!(result.headers.get("ETag"), Some("\"etag\""));
        assert_eq!(result.callback_result(), None);
    }

    #[test]
    fn to_put_object_keeps_a_callback_body() {
        let mut output = output_with_headers([("ETag", "\"etag\"")]);
        output.body = crate::ResponseBody::Buffered(Bytes::from_static(b"{\"Status\":\"OK\"}"));

        let result = to_put_object(output).unwrap();
        assert_eq!(result.callback_result(), Some("{\"Status\":\"OK\"}"));
        assert_eq!(result.etag(), "\"etag\"");
    }

    // ===== get_object =====

    #[test]
    fn from_get_object_maps_headers_and_queries() {
        let request = GetObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            if_match: Some("etag".to_string()),
            if_none_match: Some("other-etag".to_string()),
            if_modified_since: Some("since".to_string()),
            if_unmodified_since: Some("unmodified".to_string()),
            range: Some("bytes=0-9".to_string()),
            range_behavior: Some("standard".to_string()),
            response_cache_control: Some("no-cache".to_string()),
            response_content_disposition: Some("attachment".to_string()),
            response_content_encoding: Some("gzip".to_string()),
            response_content_language: Some("en".to_string()),
            response_content_type: Some("text/plain".to_string()),
            response_expires: Some("expires".to_string()),
            version_id: Some("version-1".to_string()),
            traffic_limit: Some(245760),
            process: Some("image/resize,w_100".to_string()),
            ..Default::default()
        };

        let input = from_get_object(&request).unwrap();
        assert_eq!(input.op_name, "GetObject");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.headers.get("Bucket"), None);
        assert_eq!(input.headers.get("Key"), None);
        assert_eq!(input.headers.get("If-Match"), Some("etag"));
        assert_eq!(input.headers.get("If-None-Match"), Some("other-etag"));
        assert_eq!(input.headers.get("If-Modified-Since"), Some("since"));
        assert_eq!(input.headers.get("If-Unmodified-Since"), Some("unmodified"));
        assert_eq!(input.headers.get("Range"), Some("bytes=0-9"));
        assert_eq!(input.headers.get("x-oss-range-behavior"), Some("standard"));
        assert_eq!(input.headers.get("x-oss-traffic-limit"), Some("245760"));
        assert_eq!(
            input
                .parameters
                .get("response-cache-control")
                .map(String::as_str),
            Some("no-cache")
        );
        assert_eq!(
            input
                .parameters
                .get("response-content-disposition")
                .map(String::as_str),
            Some("attachment")
        );
        assert_eq!(
            input
                .parameters
                .get("response-content-encoding")
                .map(String::as_str),
            Some("gzip")
        );
        assert_eq!(
            input
                .parameters
                .get("response-content-language")
                .map(String::as_str),
            Some("en")
        );
        assert_eq!(
            input
                .parameters
                .get("response-content-type")
                .map(String::as_str),
            Some("text/plain")
        );
        assert_eq!(
            input.parameters.get("response-expires").map(String::as_str),
            Some("expires")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(
            input.parameters.get("x-oss-process").map(String::as_str),
            Some("image/resize,w_100")
        );
    }

    #[test]
    fn from_get_object_custom_query_case_sensitive() {
        let mut request = GetObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };
        // Query keys are case-sensitive: "VERSIONID" does not override "versionId".
        request.set_parameter("VERSIONID", "version-2");
        request.set_parameter("new-param", "new-value");

        let input = from_get_object(&request).unwrap();
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(
            input.parameters.get("VERSIONID").map(String::as_str),
            Some("version-2")
        );
        assert_eq!(
            input.parameters.get("new-param").map(String::as_str),
            Some("new-value")
        );
    }

    /// Reads a body through the stream the result keeps.
    async fn read_all(result: &mut GetObjectResult) -> Vec<u8> {
        let mut data = Vec::new();
        while let Some(chunk) = result.body_mut().next().await {
            data.extend_from_slice(&chunk.expect("a chunk"));
        }
        data
    }

    #[tokio::test]
    async fn to_get_object_reads_headers_and_body() {
        let mut output = output_with_headers([
            ("Content-Length", "1024"),
            ("Content-Range", "bytes 0-9/1024"),
            ("Content-Type", "text/plain"),
            ("ETag", "\"etag\""),
            ("Last-Modified", "Fri, 13 Nov 2015 14:47:53 GMT"),
            ("x-oss-storage-class", "Standard"),
            ("Content-MD5", "md5"),
            ("x-oss-server-side-encryption", "AES256"),
            ("x-oss-server-side-data-encryption", "SM4"),
            ("x-oss-server-side-encryption-key-id", "key-id"),
            ("x-oss-object-type", "Normal"),
            ("x-oss-next-append-position", "1024"),
            ("x-oss-hash-crc64ecma", "1234567890"),
            ("x-oss-expiration", "expiry-date=\"...\""),
            ("x-oss-restore", "ongoing-request=\"true\""),
            ("x-oss-process-status", "status"),
            ("x-oss-tagging-count", "2"),
            ("x-oss-delete-marker", "true"),
            ("x-oss-version-id", "version-1"),
        ]);
        output.body = crate::ResponseBody::Buffered(Bytes::from_static(b"hello"));

        let mut result = to_get_object(output).unwrap();
        assert_eq!(result.content_length(), 1024);
        assert_eq!(result.content_range(), "bytes 0-9/1024");
        assert_eq!(result.content_type(), "text/plain");
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.last_modified(), "Fri, 13 Nov 2015 14:47:53 GMT");
        assert_eq!(
            result.last_modified_time(),
            DateTime::from_timestamp(1447426073, 0)
        );
        assert_eq!(result.storage_class(), "Standard");
        assert_eq!(result.content_md5(), "md5");
        assert_eq!(result.server_side_encryption(), "AES256");
        assert_eq!(result.server_side_data_encryption(), "SM4");
        assert_eq!(result.sse_kms_key_id(), "key-id");
        assert_eq!(result.object_type(), "Normal");
        assert_eq!(result.next_append_position(), Some(1024));
        assert_eq!(result.hash_crc64(), "1234567890");
        assert_eq!(result.expiration(), "expiry-date=\"...\"");
        assert_eq!(result.restore(), "ongoing-request=\"true\"");
        assert_eq!(result.process_status(), "status");
        assert_eq!(result.tagging_count(), 2);
        assert!(result.delete_marker());
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(read_all(&mut result).await, b"hello");
    }

    /// A response with no body keeps a stream that reads as finished, before and
    /// after the stream is taken out.
    #[tokio::test]
    async fn to_get_object_of_a_bodyless_response_reads_as_finished() {
        let mut result = to_get_object(output_with_headers([("Content-Length", "0")])).unwrap();

        assert!(result.body_mut().next().await.is_none());
        assert!(result.body_mut().next().await.is_none());

        let taken = result.take_body();
        assert!(taken.drain(0).await.unwrap().is_empty());
        assert!(result.body_mut().next().await.is_none());
        assert_eq!(read_all(&mut result).await, Vec::<u8>::new());
    }

    #[test]
    fn to_get_object_tolerates_malformed_headers() {
        let output = output_with_headers([
            ("Content-Length", "not-a-number"),
            ("x-oss-tagging-count", "abc"),
            ("x-oss-delete-marker", "maybe"),
        ]);

        let result = to_get_object(output).unwrap();
        assert_eq!(result.content_length(), -1);
        assert_eq!(result.tagging_count(), -1);
        assert!(!result.delete_marker());
        // The getters collapse the absence to the default sentinels.
        assert_eq!(result.content_length(), -1);
        assert_eq!(result.tagging_count(), -1);
        assert!(!result.delete_marker());
        assert_eq!(result.etag(), "");
    }

    // ===== head_object =====

    #[test]
    fn from_head_object_maps_fields() {
        let request = HeadObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            if_match: Some("etag".to_string()),
            if_none_match: Some("other-etag".to_string()),
            if_modified_since: Some("since".to_string()),
            if_unmodified_since: Some("unmodified".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_head_object(&request).unwrap();
        assert_eq!(input.op_name, "HeadObject");
        assert_eq!(input.method, http::Method::HEAD);
        assert_eq!(input.headers.get("Bucket"), None);
        assert_eq!(input.headers.get("Key"), None);
        assert_eq!(input.headers.get("If-Match"), Some("etag"));
        assert_eq!(input.headers.get("If-None-Match"), Some("other-etag"));
        assert_eq!(input.headers.get("If-Modified-Since"), Some("since"));
        assert_eq!(input.headers.get("If-Unmodified-Since"), Some("unmodified"));
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
    }

    #[test]
    fn to_head_object_reads_headers() {
        let output = output_with_headers([
            ("Content-Length", "1024"),
            ("Content-Type", "text/plain"),
            ("ETag", "\"etag\""),
            ("Last-Modified", "Fri, 13 Nov 2015 14:47:53 GMT"),
            ("x-oss-storage-class", "Standard"),
            ("Content-MD5", "md5"),
            ("x-oss-server-side-encryption", "AES256"),
            ("x-oss-server-side-data-encryption", "SM4"),
            ("x-oss-server-side-encryption-key-id", "key-id"),
            ("x-oss-object-type", "Normal"),
            ("x-oss-next-append-position", "1024"),
            ("x-oss-hash-crc64ecma", "1234567890"),
            ("x-oss-expiration", "expiry-date=\"...\""),
            ("x-oss-restore", "ongoing-request=\"true\""),
            ("x-oss-process-status", "status"),
            ("x-oss-tagging-count", "2"),
            ("x-oss-delete-marker", "false"),
            ("x-oss-version-id", "version-1"),
            ("x-oss-sealed-time", "sealed"),
            ("x-oss-transition-time", "transition"),
            ("x-oss-last-access-time", "access"),
        ]);

        let result = to_head_object(output).unwrap();
        assert_eq!(result.content_length(), 1024);
        assert_eq!(result.content_type(), "text/plain");
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.last_modified(), "Fri, 13 Nov 2015 14:47:53 GMT");
        assert_eq!(
            result.last_modified_time(),
            DateTime::from_timestamp(1447426073, 0)
        );
        assert_eq!(result.storage_class(), "Standard");
        assert_eq!(result.content_md5(), "md5");
        assert_eq!(result.server_side_encryption(), "AES256");
        assert_eq!(result.server_side_data_encryption(), "SM4");
        assert_eq!(result.sse_kms_key_id(), "key-id");
        assert_eq!(result.object_type(), "Normal");
        assert_eq!(result.next_append_position(), Some(1024));
        assert_eq!(result.hash_crc64(), "1234567890");
        assert_eq!(result.expiration(), "expiry-date=\"...\"");
        assert_eq!(result.restore(), "ongoing-request=\"true\"");
        assert_eq!(result.process_status(), "status");
        assert_eq!(result.tagging_count(), 2);
        assert!(!result.delete_marker());
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.sealed_time(), "sealed");
        assert_eq!(result.transition_time(), "transition");
        assert_eq!(result.last_access_time(), "access");
    }

    #[test]
    fn get_and_head_object_parse_next_append_position_consistently() {
        for (header, expected) in [
            (None, None),
            (Some("0"), Some(0)),
            (Some("9223372036854775807"), Some(i64::MAX)),
            (Some("9223372036854775808"), None),
            (Some(""), None),
            (Some("-1"), None),
            (Some("invalid"), None),
        ] {
            let output = || match header {
                Some(value) => output_with_headers([("x-oss-next-append-position", value)]),
                None => output_with_headers([]),
            };
            let get = to_get_object(output()).unwrap();
            let head = to_head_object(output()).unwrap();
            assert_eq!(get.next_append_position(), expected, "GET {header:?}");
            assert_eq!(head.next_append_position(), expected, "HEAD {header:?}");
        }
    }

    // ===== delete_object =====

    #[test]
    fn from_delete_object_maps_fields() {
        let request = DeleteObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_delete_object(&request).unwrap();
        assert_eq!(input.op_name, "DeleteObject");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
    }

    #[test]
    fn to_delete_object_reads_headers() {
        let output = output_with_headers([
            ("x-oss-delete-marker", "true"),
            ("x-oss-version-id", "version-1"),
        ]);

        let result = to_delete_object(output).unwrap();
        assert!(result.delete_marker());
        assert_eq!(result.version_id(), "version-1");
    }

    // ===== copy_object =====

    #[test]
    fn from_copy_object_requires_source_key() {
        let request = CopyObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_copy_object(&request)
            .expect_err("source key is required")
            .to_string();
        assert!(err.contains("source_key"), "{err}");

        // An empty source key is rejected rather than quietly dropping the header,
        // which is what the service would answer with a 400.
        let request = CopyObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            source_key: Some(String::new()),
            ..Default::default()
        };
        let err = from_copy_object(&request)
            .expect_err("an empty source key is invalid")
            .to_string();
        assert!(err.contains("source_key"), "{err}");
    }

    #[test]
    fn from_copy_object_source_bucket_falls_back_to_the_destination() {
        // No source bucket at all: the copy reads from the destination bucket.
        let request = CopyObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            source_key: Some("source-key".to_string()),
            ..Default::default()
        };
        let input = from_copy_object(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some("/bucket/source-key")
        );

        // An empty source bucket is the same case.
        let request = CopyObjectRequest {
            source_bucket: Some(String::new()),
            ..request
        };
        let input = from_copy_object(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some("/bucket/source-key")
        );
    }

    #[test]
    fn from_copy_object_encodes_the_source_key() {
        let request = CopyObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            source_bucket: Some("source-bucket".to_string()),
            source_key: Some("dir/测试 文件+a#b?c%d%2Ff.txt".to_string()),
            source_version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_copy_object(&request).unwrap();
        // Every byte outside the unreserved set is escaped, so the only bare '?'
        // left is the one the SDK adds for the version id, and a key carrying a
        // literal escape survives the service-side decode intact.
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some(
                "/source-bucket/dir%2F%E6%B5%8B%E8%AF%95%20%E6%96%87%E4%BB%B6%2Ba%23b%3Fc%25d%252Ff.txt?versionId=version-1"
            )
        );
    }

    #[test]
    fn from_copy_object_maps_fields() {
        let request = CopyObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            source_bucket: Some("source-bucket".to_string()),
            source_key: Some("source-key".to_string()),
            source_version_id: Some("version-1".to_string()),
            forbid_overwrite: Some("true".to_string()),
            copy_source_if_match: Some("etag".to_string()),
            copy_source_if_none_match: Some("other-etag".to_string()),
            copy_source_if_unmodified_since: Some("unmodified".to_string()),
            copy_source_if_modified_since: Some("modified".to_string()),
            metadata_directive: Some("REPLACE".to_string()),
            server_side_encryption: Some("AES256".to_string()),
            server_side_encryption_key_id: Some("key-id".to_string()),
            object_acl: Some("private".to_string()),
            storage_class: Some("IA".to_string()),
            tagging: Some("a=b".to_string()),
            tagging_directive: Some("REPLACE".to_string()),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            ..Default::default()
        };

        let input = from_copy_object(&request).unwrap();
        assert_eq!(input.op_name, "CopyObject");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some("/source-bucket/source-key?versionId=version-1")
        );
        assert_eq!(input.headers.get("x-oss-forbid-overwrite"), Some("true"));
        assert_eq!(
            input.headers.get("x-oss-copy-source-if-match"),
            Some("etag")
        );
        assert_eq!(
            input.headers.get("x-oss-copy-source-if-none-match"),
            Some("other-etag")
        );
        assert_eq!(
            input.headers.get("x-oss-copy-source-if-unmodified-since"),
            Some("unmodified")
        );
        assert_eq!(
            input.headers.get("x-oss-copy-source-if-modified-since"),
            Some("modified")
        );
        assert_eq!(
            input.headers.get("x-oss-metadata-directive"),
            Some("REPLACE")
        );
        assert_eq!(
            input.headers.get("x-oss-server-side-encryption"),
            Some("AES256")
        );
        assert_eq!(
            input.headers.get("x-oss-server-side-encryption-key-id"),
            Some("key-id")
        );
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
        assert_eq!(input.headers.get("x-oss-storage-class"), Some("IA"));
        assert_eq!(input.headers.get("x-oss-tagging"), Some("a=b"));
        assert_eq!(
            input.headers.get("x-oss-tagging-directive"),
            Some("REPLACE")
        );
        assert_eq!(input.headers.get("x-oss-meta-author"), Some("alice"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.parameters.is_empty());
    }

    #[test]
    fn to_copy_object_xml_body_overrides_headers() {
        let mut output = output_with_headers([
            ("ETag", "\"header-etag\""),
            ("LastModified", "Fri, 13 Nov 2015 14:47:53 GMT"),
            ("x-oss-version-id", "version-1"),
            ("x-oss-copy-source-version-id", "source-version-1"),
            ("x-oss-hash-crc64ecma", "1234567890"),
        ]);
        output.body = crate::ResponseBody::Buffered(Bytes::from_static(b"<CopyObjectResult><ETag>\"xml-etag\"</ETag><LastModified>2024-01-02T03:04:05.000Z</LastModified></CopyObjectResult>"));

        let result = to_copy_object(output).unwrap();
        assert_eq!(result.etag(), "\"xml-etag\"");
        assert_eq!(
            result.last_modified_time(),
            DateTime::from_timestamp(1704164645, 0),
            "the XML element must win over the header"
        );
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.copy_source_version_id(), "source-version-1");
        assert_eq!(result.hash_crc64(), "1234567890");
    }

    #[test]
    fn to_copy_object_empty_body_keeps_headers() {
        let output = output_with_headers([
            ("ETag", "\"header-etag\""),
            ("LastModified", "Fri, 13 Nov 2015 14:47:53 GMT"),
        ]);

        let result = to_copy_object(output).unwrap();
        assert_eq!(result.etag(), "\"header-etag\"");
        assert_eq!(
            result.last_modified_time(),
            DateTime::from_timestamp(1447426073, 0),
            "the header is an HTTP-date, not an RFC3339 element"
        );
    }

    // Lazy getters must return defaults when no XML body / headers were set.
    #[test]
    fn copy_object_result_getters_default_without_body() {
        let result = CopyObjectResult::default();
        assert_eq!(result.etag(), "");
        assert_eq!(result.last_modified_time(), None);
        assert_eq!(result.version_id(), "");
        assert_eq!(result.copy_source_version_id(), "");
        assert_eq!(result.hash_crc64(), "");
    }

    // ===== delete_multiple_objects =====

    #[tokio::test]
    async fn from_delete_multiple_objects_serializes_xml_and_md5() {
        let request = DeleteMultipleObjectsRequest {
            bucket: Some("bucket".to_string()),
            delete: Some(Delete {
                objects: vec![ObjectIdentifier {
                    key: "k1".to_string(),
                    version_id: None,
                }],
                quiet: Some(false),
            }),
            ..Default::default()
        };

        let input = from_delete_multiple_objects(&request).unwrap();
        assert_eq!(input.op_name, "DeleteMultipleObjects");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(input.parameters.get("delete").map(String::as_str), Some(""));
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );

        let expected_xml = "<Delete><Object><Key>k1</Key></Object><Quiet>false</Quiet></Delete>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_delete_multiple_objects_escapes_the_reserved_characters() {
        let request = DeleteMultipleObjectsRequest {
            bucket: Some("bucket".to_string()),
            delete: Some(Delete {
                objects: vec![
                    ObjectIdentifier {
                        key: "key1&1".to_string(),
                        version_id: None,
                    },
                    ObjectIdentifier {
                        key: "key2".to_string(),
                        version_id: Some("id-2".to_string()),
                    },
                ],
                quiet: None,
            }),
            ..Default::default()
        };

        let input = from_delete_multiple_objects(&request).unwrap();
        let expected_xml = "<Delete><Object><Key>key1&amp;1</Key></Object><Object><Key>key2</Key>\
                            <VersionId>id-2</VersionId></Object></Delete>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[tokio::test]
    async fn from_delete_multiple_objects_escapes_characters_outside_xml() {
        let request = DeleteMultipleObjectsRequest {
            bucket: Some("bucket".to_string()),
            delete: Some(Delete {
                objects: vec![ObjectIdentifier {
                    key: "a\u{1}\tb<\"\u{FFFE}>".to_string(),
                    version_id: None,
                }],
                quiet: Some(true),
            }),
            ..Default::default()
        };

        let input = from_delete_multiple_objects(&request).unwrap();
        let expected_xml = "<Delete><Object><Key>a&#x01;&#x9;b&lt;&#34;\u{FFFD}&gt;</Key></Object>\
             <Quiet>true</Quiet></Delete>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_delete_multiple_objects_encoding_type_override() {
        let request = DeleteMultipleObjectsRequest {
            bucket: Some("bucket".to_string()),
            encoding_type: Some("url".to_string()),
            ..Default::default()
        };

        let input = from_delete_multiple_objects(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
    }

    #[test]
    fn to_delete_multiple_objects_decodes_keys() {
        let mut output = output_with_body(
            "<DeleteResult><Deleted><Key>a%2Fb</Key><VersionId>v1</VersionId></Deleted><EncodingType>url</EncodingType></DeleteResult>",
        );
        output.status = 200;

        let result = to_delete_multiple_objects(output).unwrap();
        assert_eq!(result.deleted_objects.len(), 1);
        assert_eq!(result.deleted_objects[0].key.as_deref(), Some("a/b"));
        assert_eq!(result.deleted_objects[0].version_id.as_deref(), Some("v1"));
        assert_eq!(result.encoding_type(), "url");
        assert_eq!(result.status, 200);

        // Write-back keeps absent children absent.
        let xml =
            quick_xml::se::to_string_with_root("Deleted", &result.deleted_objects[0]).unwrap();
        assert_eq!(
            xml,
            "<Deleted><Key>a/b</Key><VersionId>v1</VersionId></Deleted>"
        );
    }

    #[test]
    fn to_delete_multiple_objects_quiet_empty_body() {
        let output = output_with_body("");

        let result = to_delete_multiple_objects(output).unwrap();
        assert!(result.deleted_objects.is_empty());
        assert_eq!(result.status, 200);
    }

    // ===== get_object_meta =====

    #[test]
    fn from_get_object_meta_maps_fields() {
        let request = GetObjectMetaRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_get_object_meta(&request).unwrap();
        assert_eq!(input.op_name, "GetObjectMeta");
        assert_eq!(input.method, http::Method::HEAD);
        assert_eq!(
            input.parameters.get("objectMeta").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_get_object_meta_reads_headers() {
        let output = output_with_headers([
            ("Content-Length", "1024"),
            ("ETag", "\"etag\""),
            ("x-oss-transition-time", "transition"),
            ("x-oss-last-access-time", "access"),
            ("Last-Modified", "Fri, 13 Nov 2015 14:47:53 GMT"),
            ("x-oss-sealed-time", "sealed"),
            ("x-oss-version-id", "version-1"),
        ]);

        let result = to_get_object_meta(output).unwrap();
        assert_eq!(result.content_length(), 1024);
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.transition_time(), "transition");
        assert_eq!(result.last_access_time(), "access");
        assert_eq!(result.last_modified(), "Fri, 13 Nov 2015 14:47:53 GMT");
        assert_eq!(
            result.last_modified_time(),
            DateTime::from_timestamp(1447426073, 0)
        );
        assert_eq!(result.sealed_time(), "sealed");
        assert_eq!(result.version_id(), "version-1");
    }

    #[test]
    fn from_put_object_requires_bucket_and_key() {
        // Absent bucket is rejected.
        let err = from_put_object(&PutObjectRequest::default()).unwrap_err();
        assert!(err.to_string().contains("bucket"));

        // Present but empty bucket is rejected too (present AND non-empty).
        let request = PutObjectRequest {
            bucket: Some(String::new()),
            ..Default::default()
        };
        let err = from_put_object(&request).unwrap_err();
        assert!(err.to_string().contains("bucket"));

        // Bucket ok, absent key is rejected.
        let request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_object(&request).unwrap_err();
        assert!(err.to_string().contains("key"));

        // Both present and non-empty passes.
        let request = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        assert!(from_put_object(&request).is_ok());
    }

    // ===== append_object =====

    #[tokio::test]
    async fn from_append_object_maps_all_fields() {
        let request = AppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            position: Some(0),
            cache_control: Some("no-cache".to_string()),
            content_disposition: Some("attachment".to_string()),
            content_encoding: Some("gzip".to_string()),
            content_length: Some(1024),
            content_md5: Some("md5".to_string()),
            content_type: Some("text/plain".to_string()),
            expires: Some("Expires".to_string()),
            forbid_overwrite: Some("true".to_string()),
            server_side_encryption: Some("AES256".to_string()),
            server_side_data_encryption: Some("SM4".to_string()),
            server_side_encryption_key_id: Some("key-id".to_string()),
            object_acl: Some("private".to_string()),
            storage_class: Some("IA".to_string()),
            tagging: Some("a=b".to_string()),
            traffic_limit: Some(245760),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            body: Some(RequestBody::from_string("hello")),
            ..Default::default()
        };

        let input = from_append_object(&request).unwrap();
        assert_eq!(input.op_name, "AppendObject");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.key.as_deref(), Some("key"));
        assert_eq!(input.parameters.get("append").map(String::as_str), Some(""));
        assert_eq!(
            input.parameters.get("position").map(String::as_str),
            Some("0")
        );
        assert_eq!(input.headers.get("Cache-Control"), Some("no-cache"));
        assert_eq!(input.headers.get("Content-Disposition"), Some("attachment"));
        assert_eq!(input.headers.get("Content-Encoding"), Some("gzip"));
        assert_eq!(input.headers.get("Content-Length"), Some("1024"));
        assert_eq!(input.headers.get("Content-MD5"), Some("md5"));
        assert_eq!(input.headers.get("Content-Type"), Some("text/plain"));
        assert_eq!(input.headers.get("Expires"), Some("Expires"));
        assert_eq!(input.headers.get("x-oss-forbid-overwrite"), Some("true"));
        assert_eq!(
            input.headers.get("x-oss-server-side-encryption"),
            Some("AES256")
        );
        assert_eq!(
            input.headers.get("x-oss-server-side-data-encryption"),
            Some("SM4")
        );
        assert_eq!(
            input.headers.get("x-oss-server-side-encryption-key-id"),
            Some("key-id")
        );
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
        assert_eq!(input.headers.get("x-oss-storage-class"), Some("IA"));
        assert_eq!(input.headers.get("x-oss-tagging"), Some("a=b"));
        assert_eq!(input.headers.get("x-oss-traffic-limit"), Some("245760"));
        assert_eq!(input.headers.get("x-oss-meta-author"), Some("alice"));
        assert_eq!(drain_input_body(&input).await, b"hello");
    }

    #[test]
    fn from_append_object_leaves_content_type_to_the_client() {
        let request = AppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            position: Some(0),
            ..Default::default()
        };

        // No default Content-Type: the facade either keeps what the caller set or
        // looks the type up from the key.
        let input = from_append_object(&request).unwrap();
        assert_eq!(input.headers.get("Content-Type"), None);
    }

    #[test]
    fn from_append_object_requires_position() {
        let request = AppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_append_object(&request).unwrap_err();
        assert!(err.to_string().contains("position"));
    }

    #[test]
    fn from_append_object_rejects_a_negative_position() {
        let request = AppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            position: Some(-1),
            ..Default::default()
        };
        let err = from_append_object(&request).unwrap_err();
        assert!(err.to_string().contains("position"));
    }

    #[test]
    fn from_append_object_does_not_send_the_initial_crc() {
        let request = AppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            position: Some(6),
            init_hash_crc64: Some(1234567890),
            ..Default::default()
        };

        // It only seeds the client-side checksum, so nothing carries it.
        let input = from_append_object(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-hash-crc64ecma"), None);
        assert_eq!(
            input.parameters.get("position").map(String::as_str),
            Some("6")
        );
    }

    #[test]
    fn to_append_object_reads_headers() {
        let output = output_with_headers([
            ("x-oss-version-id", "version-1"),
            ("x-oss-hash-crc64ecma", "14741617095266562575"),
            ("x-oss-next-append-position", "1024"),
            ("x-oss-server-side-encryption", "KMS"),
            ("x-oss-server-side-data-encryption", "SM4"),
            ("x-oss-server-side-encryption-key-id", "key-id"),
        ]);

        let result = to_append_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.hash_crc64(), "14741617095266562575");
        assert_eq!(result.hash_crc64_as_u64(), 14741617095266562575);
        assert_eq!(result.next_position(), 1024);
        assert_eq!(result.server_side_encryption(), "KMS");
        assert_eq!(result.server_side_data_encryption(), "SM4");
        assert_eq!(result.sse_kms_key_id(), "key-id");
    }

    #[test]
    fn to_append_object_defaults_when_headers_are_absent() {
        let result = to_append_object(OperationOutput::default()).unwrap();
        assert_eq!(result.next_position(), -1);
        assert_eq!(result.version_id(), "");
        assert_eq!(result.hash_crc64(), "");
        assert_eq!(result.hash_crc64_as_u64(), 0);
    }

    #[test]
    fn to_append_object_crc_of_a_non_numeric_header() {
        let output = output_with_headers([("x-oss-hash-crc64ecma", "not-a-number")]);
        let result = to_append_object(output).unwrap();
        assert_eq!(result.hash_crc64(), "not-a-number");
        assert_eq!(result.hash_crc64_as_u64(), 0);
    }

    // ===== seal_append_object =====

    #[test]
    fn from_seal_append_object_maps_fields() {
        let request = SealAppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            position: Some(1024),
            ..Default::default()
        };

        let input = from_seal_append_object(&request).unwrap();
        assert_eq!(input.op_name, "SealAppendObject");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.key.as_deref(), Some("key"));
        assert_eq!(input.parameters.get("seal").map(String::as_str), Some(""));
        assert_eq!(
            input.parameters.get("position").map(String::as_str),
            Some("1024")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[test]
    fn from_seal_append_object_requires_position() {
        let request = SealAppendObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_seal_append_object(&request).unwrap_err();
        assert!(err.to_string().contains("position"));
    }

    #[test]
    fn to_seal_append_object_reads_headers() {
        let output = output_with_headers([("x-oss-sealed-time", "sealed")]);
        let result = to_seal_append_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.sealed_time(), "sealed");
    }

    #[test]
    fn to_seal_append_object_defaults_when_header_is_absent() {
        let result = to_seal_append_object(OperationOutput::default()).unwrap();
        assert_eq!(result.sealed_time(), "");
    }

    // ===== restore_object =====

    #[tokio::test]
    async fn from_restore_object_serializes_xml_and_md5() {
        let request = RestoreObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            restore_request: Some(RestoreRequest {
                days: Some(2),
                job_parameters: Some(JobParameters {
                    tier: Some("Standard".to_string()),
                }),
            }),
            ..Default::default()
        };

        let input = from_restore_object(&request).unwrap();
        assert_eq!(input.op_name, "RestoreObject");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(
            input.parameters.get("restore").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<RestoreRequest><Days>2</Days><JobParameters><Tier>Standard</Tier>\
             </JobParameters></RestoreRequest>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_restore_object_without_body_states_only_required_fields() {
        let request = RestoreObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };

        let input = from_restore_object(&request).unwrap();
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(!input.parameters.contains_key("versionId"));
    }

    #[test]
    fn from_restore_object_requires_bucket_and_key() {
        let err = from_restore_object(&RestoreObjectRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = RestoreObjectRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_restore_object(&request)
            .expect_err("key is required")
            .to_string();
        assert!(err.contains("key"), "{err}");
    }

    #[test]
    fn to_restore_object_reads_headers() {
        let output = output_with_headers([
            ("x-oss-version-id", "version-1"),
            ("x-oss-object-restore-priority", "Standard"),
        ]);

        let result = to_restore_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.restore_priority(), "Standard");
    }

    #[test]
    fn to_restore_object_defaults_when_headers_are_absent() {
        let result = to_restore_object(OperationOutput::default()).unwrap();
        assert_eq!(result.version_id(), "");
        assert_eq!(result.restore_priority(), "");
    }

    // ===== clean_restored_object =====

    #[test]
    fn from_clean_restored_object_maps_fields() {
        let request = CleanRestoredObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_clean_restored_object(&request).unwrap();
        assert_eq!(input.op_name, "CleanRestoredObject");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(
            input
                .parameters
                .get("cleanRestoredObject")
                .map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[test]
    fn from_clean_restored_object_requires_bucket_and_key() {
        let err = from_clean_restored_object(&CleanRestoredObjectRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_clean_restored_object_reads_status() {
        let output = output_with_headers([("x-oss-request-id", "req-1")]);

        let result = to_clean_restored_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("req-1"));
    }

    // ===== process_object =====

    #[tokio::test]
    async fn from_process_object_maps_fields() {
        let request = ProcessObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            process: Some("image/resize,w_100".to_string()),
            ..Default::default()
        };

        let input = from_process_object(&request).unwrap();
        assert_eq!(input.op_name, "ProcessObject");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.key.as_deref(), Some("key"));
        assert_eq!(
            input.parameters.get("x-oss-process").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_body = "x-oss-process=image/resize,w_100";
        assert_eq!(drain_input_body(&input).await, expected_body.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some("hGT5ZufNzYaV12SFcAMmfQ==")
        );
    }

    #[test]
    fn from_process_object_requires_bucket_key_and_process() {
        let err = from_process_object(&ProcessObjectRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = ProcessObjectRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_process_object(&request)
            .expect_err("key is required")
            .to_string();
        assert!(err.contains("key"), "{err}");

        let request = ProcessObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_process_object(&request)
            .expect_err("process is required")
            .to_string();
        assert!(err.contains("process"), "{err}");
    }

    #[test]
    fn to_process_object_keeps_the_json_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("content-type", "application/json")]),
            body: crate::ResponseBody::Buffered(Bytes::from(
                r#"{"bucket":"bucket","object":"key","status":"OK"}"#,
            )),
            ..Default::default()
        };

        let result = to_process_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(
            result.body(),
            r#"{"bucket":"bucket","object":"key","status":"OK"}"#
        );
    }

    #[test]
    fn to_process_object_defaults_when_there_is_no_body() {
        let result = to_process_object(OperationOutput::default()).unwrap();
        assert_eq!(result.body(), "");
    }

    // ===== async_process_object =====

    #[tokio::test]
    async fn from_async_process_object_maps_fields() {
        let request = AsyncProcessObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            process: Some("video/convert,f_mp4".to_string()),
            ..Default::default()
        };

        let input = from_async_process_object(&request).unwrap();
        assert_eq!(input.op_name, "AsyncProcessObject");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(
            input
                .parameters
                .get("x-oss-async-process")
                .map(String::as_str),
            Some("")
        );
        assert!(!input.parameters.contains_key("x-oss-process"));
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_body = "x-oss-async-process=video/convert,f_mp4";
        assert_eq!(drain_input_body(&input).await, expected_body.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some("RJTEkn9TMOd8JsEECKfVaA==")
        );
    }

    #[test]
    fn from_async_process_object_requires_bucket_key_and_process() {
        let request = AsyncProcessObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_async_process_object(&request)
            .expect_err("process is required")
            .to_string();
        assert!(err.contains("process"), "{err}");
    }

    #[test]
    fn to_async_process_object_keeps_the_json_body() {
        let output = output_with_body(r#"{"EventId":"event-1","TaskId":"task-1"}"#);

        let result = to_async_process_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.body(), r#"{"EventId":"event-1","TaskId":"task-1"}"#);
    }
}
