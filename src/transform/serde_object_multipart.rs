//! Serde for object multipart operations.

use super::{
    decode_url_fields, encode_copy_source, fill_common, is_url_encoding, merge_common,
    merge_metadata, params, require_non_empty, require_positive, take_buffered_body,
};
use crate::Headers;
use crate::models::{
    AbortMultipartUploadRequest, AbortMultipartUploadResult, CompleteMultipartUploadRequest,
    CompleteMultipartUploadResult, CompleteMultipartUploadResultXml,
    InitiateMultipartUploadRequest, InitiateMultipartUploadResult,
    InitiateMultipartUploadResultXml, ListMultipartUploadsRequest, ListMultipartUploadsResult,
    ListMultipartUploadsResultXml, ListPartsRequest, ListPartsResult, ListPartsResultXml, ToWire,
    UploadPartCopyRequest, UploadPartCopyResult, UploadPartCopyResultXml, UploadPartRequest,
    UploadPartResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody};

pub(crate) fn from_initiate_multipart_upload(
    request: &InitiateMultipartUploadRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "InitiateMultipartUpload".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("uploads", ""), ("encoding-type", "url")]),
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
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.storage_class {
        input.headers.insert("x-oss-storage-class", v);
    }
    if let Some(v) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), v.clone());
    }
    merge_metadata(&mut input, &request.metadata);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_initiate_multipart_upload(
    mut output: OperationOutput,
) -> Result<InitiateMultipartUploadResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    let xml: InitiateMultipartUploadResultXml = quick_xml::de::from_str(&data_str)?;
    let mut result = InitiateMultipartUploadResult {
        bucket: xml.bucket,
        key: xml.key,
        upload_id: xml.upload_id,
        encoding_type: xml.encoding_type,
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // The upload id is an opaque hex string, so the key is the only encoded field.
    if is_url_encoding(result.encoding_type()) {
        decode_url_fields(&mut [&mut result.key]);
    }

    Ok(result)
}

pub(crate) fn from_upload_part(
    request: &UploadPartRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("upload_id", &request.upload_id)?;
    require_positive("part_number", request.part_number)?;

    let mut input = OperationInput {
        op_name: "UploadPart".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        body: request.body.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.part_number {
        input
            .parameters
            .insert("partNumber".to_string(), v.to_wire());
    }
    if let Some(v) = &request.upload_id {
        input.parameters.insert("uploadId".to_string(), v.clone());
    }

    // UploadPart carries the caller's data as its body.
    input
        .op_metadata
        .set(crate::OPM_STREAM_REQUEST, std::sync::Arc::new(true));

    Ok(input)
}

pub(crate) fn to_upload_part(
    mut output: OperationOutput,
) -> Result<UploadPartResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = UploadPartResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_upload_part_copy(
    request: &UploadPartCopyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("source_key", &request.source_key)?;
    require_non_empty("upload_id", &request.upload_id)?;
    require_positive("part_number", request.part_number)?;

    let mut input = OperationInput {
        op_name: "UploadPartCopy".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.copy_source_range {
        input.headers.insert("x-oss-copy-source-range", v);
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
    if let Some(v) = &request.part_number {
        input
            .parameters
            .insert("partNumber".to_string(), v.to_wire());
    }
    if let Some(v) = &request.upload_id {
        input.parameters.insert("uploadId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_upload_part_copy(
    mut output: OperationOutput,
) -> Result<UploadPartCopyResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let body_data = String::from_utf8_lossy(&body_bytes);
    let xml: UploadPartCopyResultXml = quick_xml::de::from_str(&body_data)?;
    let mut result = UploadPartCopyResult {
        xml_body: Some(xml),
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_list_parts(
    request: &ListPartsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("upload_id", &request.upload_id)?;

    let mut input = OperationInput {
        op_name: "ListParts".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("encoding-type", "url")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.max_parts {
        input
            .parameters
            .insert("max-parts".to_string(), v.to_wire());
    }
    if let Some(v) = &request.part_number_marker {
        input
            .parameters
            .insert("part-number-marker".to_string(), v.to_wire());
    }
    if let Some(v) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), v.clone());
    }
    if let Some(v) = &request.upload_id {
        input.parameters.insert("uploadId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_parts(
    mut output: OperationOutput,
) -> Result<ListPartsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    let xml: ListPartsResultXml = quick_xml::de::from_str(&data_str)?;
    let mut result = ListPartsResult {
        bucket: xml.bucket,
        encoding_type: xml.encoding_type,
        key: xml.key,
        upload_id: xml.upload_id,
        part_number_marker: xml.part_number_marker,
        next_part_number_marker: xml.next_part_number_marker,
        max_parts: xml.max_parts,
        is_truncated: xml.is_truncated,
        parts: xml.parts,
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // The key is the only text field the service escapes here; the part number
    // markers are integers.
    if is_url_encoding(result.encoding_type()) {
        decode_url_fields(&mut [&mut result.key]);
    }

    Ok(result)
}

pub(crate) fn from_complete_multipart_upload(
    request: &CompleteMultipartUploadRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("upload_id", &request.upload_id)?;

    let mut input = OperationInput {
        op_name: "CompleteMultipartUpload".to_string(),
        method: http::Method::POST,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("encoding-type", "url")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.forbid_overwrite {
        input.headers.insert("x-oss-forbid-overwrite", v);
    }
    if let Some(v) = &request.complete_all {
        input.headers.insert("x-oss-complete-all", v);
    }
    if let Some(v) = &request.object_acl {
        input.headers.insert("x-oss-object-acl", v);
    }
    if let Some(v) = &request.callback {
        input.headers.insert("x-oss-callback", v);
    }
    if let Some(v) = &request.callback_var {
        input.headers.insert("x-oss-callback-var", v);
    }
    if let Some(v) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), v.clone());
    }
    if let Some(v) = &request.upload_id {
        input.parameters.insert("uploadId".to_string(), v.clone());
    }

    // The `<CompleteMultipartUpload>` configuration is the XML body, sent only
    // when present. Content-MD5 is computed from the serialized body, or the
    // empty-body digest when there is none; inserted last so it always wins.
    let content_md5 = if let Some(complete) = &request.complete_multipart_upload {
        let xml_body = quick_xml::se::to_string_with_root("CompleteMultipartUpload", &complete)?;
        let md5 = calc_content_md5(xml_body.as_bytes());
        input.body = Some(RequestBody::from_string(xml_body));
        md5
    } else {
        EMPTY_CONTENT_MD5.to_string()
    };
    input.headers.insert("Content-MD5", content_md5);

    Ok(input)
}

pub(crate) fn to_complete_multipart_upload(
    mut output: OperationOutput,
    has_callback: bool,
) -> Result<CompleteMultipartUploadResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    let mut result = CompleteMultipartUploadResult::default();
    if has_callback {
        if !data_str.is_empty() {
            result.callback_result = Some(data_str.into_owned());
        }
    } else {
        result.xml_body = Some(quick_xml::de::from_str::<CompleteMultipartUploadResultXml>(
            &data_str,
        )?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // The callback body is JSON and carries no encoding type. Otherwise the key is
    // the only escaped field, since the location and the etag are already url-safe.
    if !has_callback && is_url_encoding(result.encoding_type()) {
        if let Some(xml) = &mut result.xml_body {
            decode_url_fields(&mut [&mut xml.key]);
        }
    }

    Ok(result)
}

pub(crate) fn from_abort_multipart_upload(
    request: &AbortMultipartUploadRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    require_non_empty("upload_id", &request.upload_id)?;

    let mut input = OperationInput {
        op_name: "AbortMultipartUpload".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.upload_id {
        input.parameters.insert("uploadId".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_abort_multipart_upload(
    mut output: OperationOutput,
) -> Result<AbortMultipartUploadResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = AbortMultipartUploadResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_list_multipart_uploads(
    request: &ListMultipartUploadsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "ListMultipartUploads".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("uploads", ""), ("encoding-type", "url")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.delimiter {
        input.parameters.insert("delimiter".to_string(), v.clone());
    }
    if let Some(v) = &request.max_uploads {
        input
            .parameters
            .insert("max-uploads".to_string(), v.to_wire());
    }
    if let Some(v) = &request.key_marker {
        input.parameters.insert("key-marker".to_string(), v.clone());
    }
    if let Some(v) = &request.prefix {
        input.parameters.insert("prefix".to_string(), v.clone());
    }
    if let Some(v) = &request.upload_id_marker {
        input
            .parameters
            .insert("upload-id-marker".to_string(), v.clone());
    }
    if let Some(v) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), v.clone());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_multipart_uploads(
    mut output: OperationOutput,
) -> Result<ListMultipartUploadsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    let xml: ListMultipartUploadsResultXml = quick_xml::de::from_str(&data_str)?;
    let mut result = ListMultipartUploadsResult {
        bucket: xml.bucket,
        encoding_type: xml.encoding_type,
        key_marker: xml.key_marker,
        upload_id_marker: xml.upload_id_marker,
        next_key_marker: xml.next_key_marker,
        next_upload_id_marker: xml.next_upload_id_marker,
        max_uploads: xml.max_uploads,
        is_truncated: xml.is_truncated,
        delimiter: xml.delimiter,
        prefix: xml.prefix,
        common_prefixes: xml.common_prefixes,
        uploads: xml.uploads,
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // The upload id markers are opaque hex strings, so only the key-bearing
    // fields carry an escaped form.
    if is_url_encoding(result.encoding_type()) {
        decode_url_fields(&mut [
            &mut result.prefix,
            &mut result.delimiter,
            &mut result.key_marker,
            &mut result.next_key_marker,
        ]);

        let mut keys: Vec<&mut Option<String>> = result
            .uploads
            .iter_mut()
            .map(|upload| &mut upload.key)
            .collect();
        decode_url_fields(&mut keys);

        let mut prefixes: Vec<&mut Option<String>> = result
            .common_prefixes
            .iter_mut()
            .map(|group| &mut group.prefix)
            .collect();
        decode_url_fields(&mut prefixes);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CompleteMultipartUpload, Part};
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

    // ===== initiate_multipart_upload =====

    #[test]
    fn from_initiate_multipart_upload_maps_fields() {
        let request = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            cache_control: Some("no-cache".to_string()),
            content_disposition: Some("attachment".to_string()),
            content_encoding: Some("gzip".to_string()),
            expires: Some("expires".to_string()),
            forbid_overwrite: Some("true".to_string()),
            server_side_encryption: Some("AES256".to_string()),
            server_side_data_encryption: Some("SM4".to_string()),
            server_side_encryption_key_id: Some("key-id".to_string()),
            object_acl: Some("private".to_string()),
            storage_class: Some("IA".to_string()),
            tagging: Some("a=b".to_string()),
            metadata: HashMap::from([("author".to_string(), "alice".to_string())]),
            ..Default::default()
        };

        let input = from_initiate_multipart_upload(&request).unwrap();
        assert_eq!(input.op_name, "InitiateMultipartUpload");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(
            input.parameters.get("uploads").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Cache-Control"), Some("no-cache"));
        assert_eq!(input.headers.get("Content-Disposition"), Some("attachment"));
        assert_eq!(input.headers.get("Content-Encoding"), Some("gzip"));
        assert_eq!(input.headers.get("Expires"), Some("expires"));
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
        assert_eq!(input.headers.get("x-oss-meta-author"), Some("alice"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_initiate_multipart_upload_skips_empty_strings() {
        let request = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };

        let input = from_initiate_multipart_upload(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-object-acl"), None);
        assert_eq!(input.headers.get("x-oss-storage-class"), None);
    }

    #[test]
    fn from_initiate_multipart_upload_typed_overrides_common_case_insensitive() {
        let mut request = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            storage_class: Some("IA".to_string()),
            ..Default::default()
        };
        // Different case, but header names normalize at merge time. Common is
        // applied first, then the typed property wins.
        request.set_header("x-oss-storage-class", "Archive");

        let input = from_initiate_multipart_upload(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-storage-class"), Some("IA"));
    }

    #[test]
    fn from_initiate_multipart_upload_defaults_encoding_type() {
        let request = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };

        let input = from_initiate_multipart_upload(&request).unwrap();
        assert_eq!(
            input.parameters.get("uploads").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
    }

    #[test]
    fn from_initiate_multipart_upload_typed_overrides_common_and_defaults() {
        let mut request = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        // Common is applied first, so it still wins over the SDK default; the typed
        // property then wins over both.
        request.set_parameter("encoding-type", "none");

        let input = from_initiate_multipart_upload(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("none")
        );

        let request = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            encoding_type: Some("url2".to_string()),
            ..Default::default()
        };

        let input = from_initiate_multipart_upload(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url2")
        );
    }

    #[test]
    fn to_initiate_multipart_upload_parses_xml() {
        let output = output_with_body(
            "<InitiateMultipartUploadResult><Bucket>bucket</Bucket><Key>key</Key><UploadId>upload-1</UploadId></InitiateMultipartUploadResult>",
        );

        let result = to_initiate_multipart_upload(output).unwrap();
        assert_eq!(result.bucket(), "bucket");
        assert_eq!(result.key(), "key");
        assert_eq!(result.upload_id(), "upload-1");
        assert_eq!(result.bucket(), "bucket");
        assert_eq!(result.upload_id(), "upload-1");
        // Absent EncodingType collapses to "" while staying `None` internally.
        assert!(result.encoding_type.is_none());
        assert_eq!(result.encoding_type(), "");
        assert_eq!(result.status, 200);
    }

    #[test]
    fn to_initiate_multipart_upload_decodes_the_key() {
        let output = output_with_body(
            "<InitiateMultipartUploadResult><Bucket>bucket</Bucket><Key>a%2Fb</Key><UploadId>upload-1</UploadId><EncodingType>url</EncodingType></InitiateMultipartUploadResult>",
        );

        let result = to_initiate_multipart_upload(output).unwrap();
        assert_eq!(result.encoding_type(), "url");
        assert_eq!(result.key(), "a/b");
        assert_eq!(result.upload_id(), "upload-1");
    }

    #[test]
    fn to_initiate_multipart_upload_keeps_the_wire_form_without_encoding_type() {
        let output = output_with_body(
            "<InitiateMultipartUploadResult><Key>a%2Fb</Key><UploadId>upload-1</UploadId></InitiateMultipartUploadResult>",
        );

        let result = to_initiate_multipart_upload(output).unwrap();
        assert_eq!(result.key(), "a%2Fb");
    }

    // ===== upload_part =====

    #[test]
    fn from_upload_part_maps_fields() {
        let request = UploadPartRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(3),
            upload_id: Some("upload-1".to_string()),
            body: Some(RequestBody::from_string("hello")),
            ..Default::default()
        };

        let input = from_upload_part(&request).unwrap();
        assert_eq!(input.op_name, "UploadPart");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(
            input.parameters.get("partNumber").map(String::as_str),
            Some("3")
        );
        assert_eq!(
            input.parameters.get("uploadId").map(String::as_str),
            Some("upload-1")
        );
    }

    #[test]
    fn from_upload_part_custom_query_case_sensitive() {
        let mut request = UploadPartRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(1),
            upload_id: Some("upload-1".to_string()),
            ..Default::default()
        };
        request.set_parameter("UPLOADID", "upload-2");

        let input = from_upload_part(&request).unwrap();
        // Query keys are case-sensitive: "UPLOADID" is a distinct key and does
        // not override the canonical "uploadId".
        assert_eq!(
            input.parameters.get("uploadId").map(String::as_str),
            Some("upload-1")
        );
        assert_eq!(
            input.parameters.get("UPLOADID").map(String::as_str),
            Some("upload-2")
        );
    }

    #[test]
    fn from_upload_part_requires_upload_id_and_positive_part_number() {
        // Missing upload_id is rejected at serialization time.
        let request = UploadPartRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(1),
            ..Default::default()
        };
        let err = from_upload_part(&request).unwrap_err();
        assert!(err.to_string().contains("upload_id"));

        // part_number must be strictly positive.
        let request = UploadPartRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(0),
            upload_id: Some("upload-1".to_string()),
            ..Default::default()
        };
        let err = from_upload_part(&request).unwrap_err();
        assert!(err.to_string().contains("part_number"));
    }

    #[test]
    fn to_upload_part_reads_headers() {
        let output = output_with_headers([
            ("ETag", "\"etag\""),
            ("Content-MD5", "md5"),
            ("x-oss-hash-crc64ecma", "1234567890"),
        ]);

        let result = to_upload_part(output).unwrap();
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.content_md5(), "md5");
        assert_eq!(result.hash_crc64(), "1234567890");
    }

    // ===== upload_part_copy =====

    #[test]
    fn from_upload_part_copy_maps_fields() {
        let request = UploadPartCopyRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(2),
            upload_id: Some("upload-1".to_string()),
            source_bucket: Some("source-bucket".to_string()),
            source_key: Some("source-key".to_string()),
            source_version_id: Some("version-1".to_string()),
            copy_source_range: Some("bytes=0-9".to_string()),
            copy_source_if_match: Some("etag".to_string()),
            copy_source_if_none_match: Some("other-etag".to_string()),
            copy_source_if_unmodified_since: Some("Fri, 13 Nov 2015 14:47:53 GMT".to_string()),
            copy_source_if_modified_since: Some("Wed, 28 Oct 2015 10:00:00 GMT".to_string()),
            ..Default::default()
        };

        let input = from_upload_part_copy(&request).unwrap();
        assert_eq!(input.op_name, "UploadPartCopy");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(
            input.parameters.get("partNumber").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            input.parameters.get("uploadId").map(String::as_str),
            Some("upload-1")
        );
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some("/source-bucket/source-key?versionId=version-1")
        );
        assert_eq!(
            input.headers.get("x-oss-copy-source-range"),
            Some("bytes=0-9")
        );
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
            Some("Fri, 13 Nov 2015 14:47:53 GMT")
        );
        assert_eq!(
            input.headers.get("x-oss-copy-source-if-modified-since"),
            Some("Wed, 28 Oct 2015 10:00:00 GMT")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_upload_part_copy_requires_source_key() {
        let request = UploadPartCopyRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(1),
            upload_id: Some("upload-1".to_string()),
            ..Default::default()
        };
        let err = from_upload_part_copy(&request)
            .expect_err("source key is required")
            .to_string();
        assert!(err.contains("source_key"), "{err}");

        let request = UploadPartCopyRequest {
            source_key: Some(String::new()),
            ..request
        };
        let err = from_upload_part_copy(&request)
            .expect_err("an empty source key is invalid")
            .to_string();
        assert!(err.contains("source_key"), "{err}");
    }

    #[test]
    fn from_upload_part_copy_source_bucket_falls_back_to_the_destination() {
        let request = UploadPartCopyRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(1),
            upload_id: Some("upload-1".to_string()),
            source_key: Some("source-key".to_string()),
            ..Default::default()
        };
        let input = from_upload_part_copy(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some("/bucket/source-key")
        );

        // An empty source bucket is the same case.
        let request = UploadPartCopyRequest {
            source_bucket: Some(String::new()),
            ..request
        };
        let input = from_upload_part_copy(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some("/bucket/source-key")
        );
    }

    #[test]
    fn from_upload_part_copy_encodes_the_source_key() {
        let request = UploadPartCopyRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            part_number: Some(1),
            upload_id: Some("upload-1".to_string()),
            source_bucket: Some("source-bucket".to_string()),
            source_key: Some("dir/测试 文件+a#b?c%d%2Ff.txt".to_string()),
            source_version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_upload_part_copy(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-copy-source"),
            Some(
                "/source-bucket/dir%2F%E6%B5%8B%E8%AF%95%20%E6%96%87%E4%BB%B6%2Ba%23b%3Fc%25d%252Ff.txt?versionId=version-1"
            )
        );
    }

    #[test]
    fn to_upload_part_copy_parses_xml_and_headers() {
        let mut output = output_with_body(
            "<CopyPartResult><LastModified>2024-01-01T00:00:00.000Z</LastModified><ETag>\"etag\"</ETag></CopyPartResult>",
        );
        output
            .headers
            .insert("x-oss-copy-source-version-id", "source-version-1");

        let result = to_upload_part_copy(output).unwrap();
        assert_eq!(
            result.last_modified_time(),
            DateTime::from_timestamp(1704067200, 0)
        );
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.copy_source_version_id(), "source-version-1");
    }

    // ===== list_parts =====

    #[test]
    fn from_list_parts_maps_fields() {
        let request = ListPartsRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            upload_id: Some("upload-1".to_string()),
            max_parts: Some(100),
            part_number_marker: Some(5),
            encoding_type: Some("url".to_string()),
            ..Default::default()
        };

        let input = from_list_parts(&request).unwrap();
        assert_eq!(input.op_name, "ListParts");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("uploadId").map(String::as_str),
            Some("upload-1")
        );
        assert_eq!(
            input.parameters.get("max-parts").map(String::as_str),
            Some("100")
        );
        assert_eq!(
            input
                .parameters
                .get("part-number-marker")
                .map(String::as_str),
            Some("5")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_list_parts_defaults_encoding_type() {
        let request = ListPartsRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            upload_id: Some("upload-1".to_string()),
            ..Default::default()
        };

        let input = from_list_parts(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert!(!input.parameters.contains_key("max-parts"));
        assert!(!input.parameters.contains_key("part-number-marker"));
    }

    #[test]
    fn to_list_parts_parses_xml_and_decodes_key() {
        let output = output_with_body(
            "<ListPartsResult><Bucket>bucket</Bucket><Key>a%2Fb</Key><UploadId>upload-1</UploadId><MaxParts>100</MaxParts><IsTruncated>false</IsTruncated><EncodingType>url</EncodingType><Part><PartNumber>1</PartNumber><ETag>\"etag\"</ETag><Size>5</Size></Part></ListPartsResult>",
        );

        let result = to_list_parts(output).unwrap();
        assert_eq!(result.bucket(), "bucket");
        assert_eq!(result.key(), "a/b");
        assert_eq!(result.encoding_type(), "url");
        assert_eq!(result.upload_id(), "upload-1");
        assert_eq!(result.max_parts(), 100);
        assert!(!result.is_truncated());
        assert_eq!(result.parts.len(), 1);
        assert_eq!(result.parts[0].part_number, Some(1));
        assert_eq!(result.parts[0].etag.as_deref(), Some("\"etag\""));
        assert_eq!(result.parts[0].size, Some(5));
    }

    #[test]
    fn to_list_parts_without_encoding_type_keeps_the_wire_form() {
        let output = output_with_body(
            "<ListPartsResult><Bucket>bucket</Bucket><Key>a%2Fb</Key></ListPartsResult>",
        );

        let result = to_list_parts(output).unwrap();
        assert_eq!(result.encoding_type(), "");
        assert_eq!(result.key(), "a%2Fb");
    }

    // ===== complete_multipart_upload =====

    #[tokio::test]
    async fn from_complete_multipart_upload_serializes_xml_and_md5() {
        let request = CompleteMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            upload_id: Some("upload-1".to_string()),
            forbid_overwrite: Some("true".to_string()),
            complete_all: Some("yes".to_string()),
            object_acl: Some("private".to_string()),
            callback: Some("callback-json".to_string()),
            callback_var: Some("callback-var-json".to_string()),
            complete_multipart_upload: Some(CompleteMultipartUpload {
                parts: vec![Part {
                    part_number: Some(1),
                    etag: Some("etag-value".to_string()),
                    ..Default::default()
                }],
            }),
            ..Default::default()
        };

        let input = from_complete_multipart_upload(&request).unwrap();
        assert_eq!(input.op_name, "CompleteMultipartUpload");
        assert_eq!(input.method, http::Method::POST);
        assert_eq!(
            input.parameters.get("uploadId").map(String::as_str),
            Some("upload-1")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );
        assert_eq!(input.headers.get("x-oss-forbid-overwrite"), Some("true"));
        assert_eq!(input.headers.get("x-oss-complete-all"), Some("yes"));
        assert_eq!(input.headers.get("x-oss-object-acl"), Some("private"));
        assert_eq!(input.headers.get("x-oss-callback"), Some("callback-json"));
        assert_eq!(
            input.headers.get("x-oss-callback-var"),
            Some("callback-var-json")
        );

        let expected_xml = "<CompleteMultipartUpload><Part><PartNumber>1</PartNumber><ETag>etag-value</ETag></Part></CompleteMultipartUpload>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_complete_multipart_upload_omits_list_parts_metadata() {
        let listed = to_list_parts(output_with_body(
            "<ListPartsResult><Part><PartNumber>1</PartNumber><ETag>etag-value</ETag>\
             <Size>5</Size><LastModified>2012-02-24T10:19:18Z</LastModified>\
             <HashCrc64ecma>42</HashCrc64ecma></Part></ListPartsResult>",
        ))
        .unwrap();
        assert_eq!(listed.parts[0].size, Some(5));
        assert!(listed.parts[0].last_modified.is_some());
        assert_eq!(listed.parts[0].hash_crc64.as_deref(), Some("42"));

        let request = CompleteMultipartUploadRequest {
            bucket: Some("bucket".into()),
            key: Some("key".into()),
            upload_id: Some("upload-1".into()),
            complete_multipart_upload: Some(CompleteMultipartUpload {
                parts: listed.parts,
            }),
            ..Default::default()
        };
        let input = from_complete_multipart_upload(&request).unwrap();
        let expected_xml = "<CompleteMultipartUpload><Part><PartNumber>1</PartNumber><ETag>etag-value</ETag></Part></CompleteMultipartUpload>";
        let body = input.body.as_ref().unwrap().as_shared_bytes().unwrap();
        assert_eq!(body.as_ref(), expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_complete_multipart_upload_encoding_type_wins_over_the_default() {
        let request = CompleteMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            upload_id: Some("upload-1".to_string()),
            encoding_type: Some("none".to_string()),
            ..Default::default()
        };

        let input = from_complete_multipart_upload(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("none")
        );
    }

    #[test]
    fn to_complete_multipart_upload_parses_xml_and_headers() {
        let mut output = output_with_body(
            "<CompleteMultipartUploadResult><Location>http://bucket.oss.example.com/key</Location><Bucket>bucket</Bucket><Key>key</Key><ETag>\"etag\"</ETag></CompleteMultipartUploadResult>",
        );
        output.headers.insert("x-oss-version-id", "version-1");

        let result = to_complete_multipart_upload(output, false).unwrap();
        assert_eq!(result.location(), "http://bucket.oss.example.com/key");
        assert_eq!(result.bucket(), "bucket");
        assert_eq!(result.key(), "key");
        assert_eq!(result.etag(), "\"etag\"");
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.callback_result(), None);
    }

    #[test]
    fn to_complete_multipart_upload_decodes_the_key() {
        let output = output_with_body(
            "<CompleteMultipartUploadResult><Bucket>bucket</Bucket><Key>a%2Fb</Key><ETag>\"etag\"</ETag><EncodingType>url</EncodingType></CompleteMultipartUploadResult>",
        );

        let result = to_complete_multipart_upload(output, false).unwrap();
        assert_eq!(result.encoding_type(), "url");
        assert_eq!(result.key(), "a/b");
        assert_eq!(result.etag(), "\"etag\"");
    }

    #[test]
    fn to_complete_multipart_upload_keeps_the_wire_form_without_encoding_type() {
        let output = output_with_body(
            "<CompleteMultipartUploadResult><Key>a%2Fb</Key></CompleteMultipartUploadResult>",
        );

        let result = to_complete_multipart_upload(output, false).unwrap();
        assert_eq!(result.encoding_type(), "");
        assert_eq!(result.key(), "a%2Fb");
    }

    /// A callback is answered with the callback server's JSON instead of the XML
    /// result.
    #[test]
    fn to_complete_multipart_upload_keeps_a_callback_body() {
        let output = output_with_body("{\"Status\":\"OK\",\"RequestId\":\"6\"}");

        let result = to_complete_multipart_upload(output, true).unwrap();
        assert_eq!(
            result.callback_result(),
            Some("{\"Status\":\"OK\",\"RequestId\":\"6\"}")
        );
        assert!(result.xml_body.is_none());
        assert_eq!(result.location(), "");
    }

    #[test]
    fn to_complete_multipart_upload_keeps_nothing_for_an_empty_callback_body() {
        let output = OperationOutput::default();

        let result = to_complete_multipart_upload(output, true).unwrap();
        assert_eq!(result.callback_result(), None);
        assert!(result.xml_body.is_none());
    }

    // ===== abort_multipart_upload =====

    #[test]
    fn from_abort_multipart_upload_maps_fields() {
        let request = AbortMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            upload_id: Some("upload-1".to_string()),
            ..Default::default()
        };

        let input = from_abort_multipart_upload(&request).unwrap();
        assert_eq!(input.op_name, "AbortMultipartUpload");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(
            input.parameters.get("uploadId").map(String::as_str),
            Some("upload-1")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_abort_multipart_upload_updates_common() {
        let output = output_with_headers([]);

        let result = to_abort_multipart_upload(output).unwrap();
        assert_eq!(result.status, 200);
    }

    // ===== list_multipart_uploads =====

    #[test]
    fn from_list_multipart_uploads_maps_fields() {
        let request = ListMultipartUploadsRequest {
            bucket: Some("bucket".to_string()),
            delimiter: Some("/".to_string()),
            max_uploads: Some(100),
            key_marker: Some("marker".to_string()),
            prefix: Some("prefix/".to_string()),
            upload_id_marker: Some("upload-marker".to_string()),
            encoding_type: Some("url".to_string()),
            ..Default::default()
        };

        let input = from_list_multipart_uploads(&request).unwrap();
        assert_eq!(input.op_name, "ListMultipartUploads");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("uploads").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("delimiter").map(String::as_str),
            Some("/")
        );
        assert_eq!(
            input.parameters.get("max-uploads").map(String::as_str),
            Some("100")
        );
        assert_eq!(
            input.parameters.get("key-marker").map(String::as_str),
            Some("marker")
        );
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("prefix/")
        );
        assert_eq!(
            input.parameters.get("upload-id-marker").map(String::as_str),
            Some("upload-marker")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_list_multipart_uploads_parses_xml_and_decodes_keys() {
        let output = output_with_body(
            "<ListMultipartUploadsResult><Bucket>bucket</Bucket><Prefix>p%2F</Prefix><Delimiter>%2F</Delimiter><KeyMarker>k%2F</KeyMarker><NextKeyMarker>n%2F</NextKeyMarker><UploadIdMarker>umarker</UploadIdMarker><NextUploadIdMarker>numarker</NextUploadIdMarker><MaxUploads>100</MaxUploads><IsTruncated>false</IsTruncated><EncodingType>url</EncodingType><CommonPrefixes><Prefix>a%2F</Prefix></CommonPrefixes><Upload><Key>a%2Fb</Key><UploadId>upload-1</UploadId></Upload></ListMultipartUploadsResult>",
        );

        let result = to_list_multipart_uploads(output).unwrap();
        assert_eq!(result.bucket(), "bucket");
        assert_eq!(result.max_uploads(), 100);
        assert!(!result.is_truncated());
        assert_eq!(result.prefix(), "p/");
        assert_eq!(result.delimiter(), "/");
        assert_eq!(result.key_marker(), "k/");
        assert_eq!(result.next_key_marker(), "n/");
        // Upload ids are opaque hex tokens that the service never escapes.
        assert_eq!(result.upload_id_marker(), "umarker");
        assert_eq!(result.next_upload_id_marker(), "numarker");
        assert_eq!(result.uploads.len(), 1);
        assert_eq!(result.uploads[0].key.as_deref(), Some("a/b"));
        assert_eq!(result.uploads[0].upload_id.as_deref(), Some("upload-1"));
        assert_eq!(result.common_prefixes().len(), 1);
        assert_eq!(result.common_prefixes()[0].prefix.as_deref(), Some("a/"));
    }

    /// A page that holds nothing but groups still states its content.
    #[test]
    fn to_list_multipart_uploads_reads_a_page_of_common_prefixes() {
        let output = output_with_body(
            "<ListMultipartUploadsResult><Bucket>bucket</Bucket><Prefix>p/</Prefix><Delimiter>/</Delimiter><IsTruncated>false</IsTruncated><CommonPrefixes><Prefix>p/a/</Prefix></CommonPrefixes><CommonPrefixes><Prefix>p/b/</Prefix></CommonPrefixes></ListMultipartUploadsResult>",
        );

        let result = to_list_multipart_uploads(output).unwrap();
        assert!(result.uploads().is_empty());
        assert_eq!(result.common_prefixes().len(), 2);
        assert_eq!(result.common_prefixes()[0].prefix.as_deref(), Some("p/a/"));
        assert_eq!(result.common_prefixes()[1].prefix.as_deref(), Some("p/b/"));
    }

    /// The next-page cursor is written `NextUploadIdMarker`, and a follow-up
    /// request has to echo exactly that value in `upload-id-marker`.
    #[test]
    fn to_list_multipart_uploads_reads_the_upload_id_markers() {
        let output = output_with_body(
            "<ListMultipartUploadsResult><Bucket>bucket</Bucket><UploadIdMarker>marker-1</UploadIdMarker><NextUploadIdMarker>marker-2</NextUploadIdMarker></ListMultipartUploadsResult>",
        );

        let result = to_list_multipart_uploads(output).unwrap();
        assert_eq!(result.upload_id_marker(), "marker-1");
        assert_eq!(result.next_upload_id_marker(), "marker-2");
    }

    #[test]
    fn to_list_multipart_uploads_without_encoding_type_keeps_the_wire_form() {
        let output = output_with_body(
            "<ListMultipartUploadsResult><Bucket>bucket</Bucket><Prefix>p%2F</Prefix><CommonPrefixes><Prefix>a%2F</Prefix></CommonPrefixes><Upload><Key>a%2Fb</Key></Upload></ListMultipartUploadsResult>",
        );

        let result = to_list_multipart_uploads(output).unwrap();
        assert_eq!(result.encoding_type(), "");
        assert_eq!(result.prefix(), "p%2F");
        assert_eq!(result.uploads[0].key.as_deref(), Some("a%2Fb"));
        assert_eq!(
            result.common_prefixes()[0].prefix.as_deref(),
            Some("a%2F"),
            "an unescaped page is handed over as it arrived"
        );
    }

    // Lazy getters must return defaults when no XML body / headers were set.
    #[test]
    fn mixed_result_getters_default_without_body() {
        let part_copy = UploadPartCopyResult::default();
        assert_eq!(part_copy.last_modified_time(), None);
        assert_eq!(part_copy.etag(), "");
        assert_eq!(part_copy.copy_source_version_id(), "");

        let complete = CompleteMultipartUploadResult::default();
        assert_eq!(complete.encoding_type(), "");
        assert_eq!(complete.location(), "");
        assert_eq!(complete.bucket(), "");
        assert_eq!(complete.key(), "");
        assert_eq!(complete.etag(), "");
        assert_eq!(complete.version_id(), "");
    }

    #[test]
    fn from_upload_part_requires_upload_id() {
        // bucket/key present, upload_id absent -> unified required check fires.
        let request = UploadPartRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_upload_part(&request).unwrap_err();
        assert!(err.to_string().contains("upload_id"));
    }
}
