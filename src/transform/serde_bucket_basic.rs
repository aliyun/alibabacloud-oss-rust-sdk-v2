//! Serde for bucket basic operations.

use super::{
    decode_url_fields, fill_common, is_url_encoding, merge_common, params, require_non_empty,
    take_buffered_body,
};
use crate::Headers;
use crate::models::{
    DeleteBucketRequest, DeleteBucketResult, GetBucketInfoRequest, GetBucketInfoResult,
    GetBucketInfoResultXml, ListObjectsRequest, ListObjectsResult, ListObjectsResultXml,
    ListObjectsV2Request, ListObjectsV2Result, ListObjectsV2ResultXml, PutBucketRequest,
    PutBucketResult, ToWire,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody};

pub(crate) fn from_put_bucket(
    request: &PutBucketRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "PutBucket".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(acl) = &request.acl {
        input.headers.insert("x-oss-acl", acl);
    }
    if let Some(v) = &request.resource_group_id {
        input.headers.insert("x-oss-resource-group-id", v);
    }
    if let Some(v) = &request.agentic_bucket {
        input.headers.insert("x-oss-agentic-bucket", v);
    }

    // The configuration is the XML body, sent only when present. Content-MD5 is
    // computed from the serialized body, or the empty-body digest when there is
    // none; inserted last so it always wins.
    let content_md5 = if let Some(configuration) = &request.create_bucket_configuration {
        let xml_body =
            quick_xml::se::to_string_with_root("CreateBucketConfiguration", &configuration)?;
        let md5 = calc_content_md5(xml_body.as_bytes());
        input.body = Some(RequestBody::from_string(xml_body));
        md5
    } else {
        EMPTY_CONTENT_MD5.to_string()
    };
    input.headers.insert("Content-MD5", content_md5);

    Ok(input)
}

pub(crate) fn to_put_bucket(
    mut output: OperationOutput,
) -> Result<PutBucketResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_delete_bucket(
    request: &DeleteBucketRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteBucket".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        ..Default::default()
    };

    // Common extension first (DeleteBucket has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket(
    mut output: OperationOutput,
) -> Result<DeleteBucketResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_info(
    request: &GetBucketInfoRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketInfo".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("bucketInfo", "")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first (GetBucketInfo has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_info(
    mut output: OperationOutput,
) -> Result<GetBucketInfoResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let mut result = if body_bytes.is_empty() {
        GetBucketInfoResult::default()
    } else {
        let body_data = String::from_utf8_lossy(&body_bytes);
        let xml: GetBucketInfoResultXml = quick_xml::de::from_str(&body_data)?;
        GetBucketInfoResult {
            bucket_info: xml.bucket_info,
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_list_objects(
    request: &ListObjectsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "ListObjects".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("encoding-type", "url")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(delimiter) = &request.delimiter {
        input
            .parameters
            .insert("delimiter".to_string(), delimiter.clone());
    }
    if let Some(marker) = &request.marker {
        input
            .parameters
            .insert("marker".to_string(), marker.clone());
    }
    if let Some(max_keys) = &request.max_keys {
        input
            .parameters
            .insert("max-keys".to_string(), max_keys.to_wire());
    }
    if let Some(prefix) = &request.prefix {
        input
            .parameters
            .insert("prefix".to_string(), prefix.clone());
    }
    if let Some(encoding_type) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), encoding_type.clone());
    }
    // Always carry Content-MD5; no body -> empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_objects(
    mut output: OperationOutput,
) -> Result<ListObjectsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    let xml: ListObjectsResultXml = quick_xml::de::from_str(&data_str)?;
    let mut result = ListObjectsResult {
        name: xml.name,
        prefix: xml.prefix,
        marker: xml.marker,
        next_marker: xml.next_marker,
        max_keys: xml.max_keys,
        delimiter: xml.delimiter,
        is_truncated: xml.is_truncated,
        encoding_type: xml.encoding_type,
        contents: xml.contents,
        common_prefixes: xml.common_prefixes,
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // Decode only when the service echoes the url encoding it applied.
    if is_url_encoding(result.encoding_type()) {
        decode_url_fields(&mut [
            &mut result.prefix,
            &mut result.marker,
            &mut result.next_marker,
            &mut result.delimiter,
        ]);

        let mut keys: Vec<&mut Option<String>> =
            result.contents.iter_mut().map(|obj| &mut obj.key).collect();
        decode_url_fields(&mut keys);

        let mut prefixes: Vec<&mut Option<String>> = result
            .common_prefixes
            .iter_mut()
            .map(|prefix| &mut prefix.prefix)
            .collect();
        decode_url_fields(&mut prefixes);
    }

    Ok(result)
}

pub(crate) fn from_list_objects_v2(
    request: &ListObjectsV2Request,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "ListObjectsV2".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("list-type", "2"), ("encoding-type", "url")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(delimiter) = &request.delimiter {
        input
            .parameters
            .insert("delimiter".to_string(), delimiter.clone());
    }
    if let Some(start_after) = &request.start_after {
        input
            .parameters
            .insert("start-after".to_string(), start_after.clone());
    }
    if let Some(continuation_token) = &request.continuation_token {
        input
            .parameters
            .insert("continuation-token".to_string(), continuation_token.clone());
    }
    if let Some(max_keys) = &request.max_keys {
        input
            .parameters
            .insert("max-keys".to_string(), max_keys.to_wire());
    }
    if let Some(prefix) = &request.prefix {
        input
            .parameters
            .insert("prefix".to_string(), prefix.clone());
    }
    if let Some(encoding_type) = &request.encoding_type {
        input
            .parameters
            .insert("encoding-type".to_string(), encoding_type.clone());
    }
    if let Some(fetch_owner) = &request.fetch_owner {
        input
            .parameters
            .insert("fetch-owner".to_string(), fetch_owner.to_wire());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_objects_v2(
    mut output: OperationOutput,
) -> Result<ListObjectsV2Result, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let data_str = String::from_utf8_lossy(&body_data);
    let xml: ListObjectsV2ResultXml = quick_xml::de::from_str(&data_str)?;
    let mut result = ListObjectsV2Result {
        name: xml.name,
        prefix: xml.prefix,
        start_after: xml.start_after,
        max_keys: xml.max_keys,
        delimiter: xml.delimiter,
        is_truncated: xml.is_truncated,
        continuation_token: xml.continuation_token,
        next_continuation_token: xml.next_continuation_token,
        encoding_type: xml.encoding_type,
        contents: xml.contents,
        common_prefixes: xml.common_prefixes,
        key_count: xml.key_count,
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // Decode only when the service echoes the url encoding it applied.
    if is_url_encoding(result.encoding_type()) {
        decode_url_fields(&mut [
            &mut result.prefix,
            &mut result.start_after,
            &mut result.delimiter,
            &mut result.continuation_token,
            &mut result.next_continuation_token,
        ]);

        let mut keys: Vec<&mut Option<String>> =
            result.contents.iter_mut().map(|obj| &mut obj.key).collect();
        decode_url_fields(&mut keys);

        let mut prefixes: Vec<&mut Option<String>> = result
            .common_prefixes
            .iter_mut()
            .map(|prefix| &mut prefix.prefix)
            .collect();
        decode_url_fields(&mut prefixes);
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CreateBucketConfiguration;
    use bytes::Bytes;
    use futures_util::StreamExt;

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

    // ===== put_bucket =====

    #[tokio::test]
    async fn from_put_bucket_maps_fields_and_md5() {
        let request = PutBucketRequest {
            bucket: Some("bucket".to_string()),
            acl: Some("private".to_string()),
            resource_group_id: Some("rg-aekz****".to_string()),
            create_bucket_configuration: Some(CreateBucketConfiguration {
                storage_class: Some("IA".to_string()),
                data_redundancy_type: Some("ZRS".to_string()),
            }),
            ..Default::default()
        };

        let input = from_put_bucket(&request).unwrap();
        assert_eq!(input.op_name, "PutBucket");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.headers.get("x-oss-acl"), Some("private"));
        assert_eq!(
            input.headers.get("x-oss-resource-group-id"),
            Some("rg-aekz****")
        );

        let expected_xml = "<CreateBucketConfiguration><StorageClass>IA</StorageClass><DataRedundancyType>ZRS</DataRedundancyType></CreateBucketConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_bucket_without_configuration_has_no_body() {
        let request = PutBucketRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_put_bucket(&request).unwrap();
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("x-oss-acl"), None);
        // A bucket created without the header belongs to the default resource group, which
        // is what leaving the header out means.
        assert_eq!(input.headers.get("x-oss-resource-group-id"), None);
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_put_bucket_with_agentic_bucket_header() {
        let request = PutBucketRequest {
            bucket: Some("space".to_string()),
            agentic_bucket: Some("mybucket-1234567890-cn-hangzhou-ab-apsr".to_string()),
            ..Default::default()
        };

        let input = from_put_bucket(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-agentic-bucket"),
            Some("mybucket-1234567890-cn-hangzhou-ab-apsr")
        );
    }

    #[test]
    fn from_put_bucket_typed_overrides_common_case_insensitive() {
        let mut request = PutBucketRequest {
            bucket: Some("bucket".to_string()),
            acl: Some("private".to_string()),
            resource_group_id: Some("rg-aekz****".to_string()),
            ..Default::default()
        };
        // Different case, but header names normalize at merge time. Common is
        // applied first, then the typed property wins.
        request.set_header("x-oss-acl", "public-read");
        request.set_header("X-OSS-Resource-Group-Id", "rg-from-bag");

        let input = from_put_bucket(&request).unwrap();
        assert_eq!(input.headers.get("x-oss-acl"), Some("private"));
        assert_eq!(
            input.headers.get("x-oss-resource-group-id"),
            Some("rg-aekz****")
        );
    }

    #[test]
    fn to_put_bucket_updates_common() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "req-1")]),
            ..Default::default()
        };

        let result = to_put_bucket(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("req-1"));
    }

    // ===== delete_bucket =====

    #[test]
    fn from_delete_bucket_maps_fields() {
        let request = DeleteBucketRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_bucket(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucket");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_delete_bucket_updates_common() {
        let output = OperationOutput {
            status: 204,
            ..Default::default()
        };

        let result = to_delete_bucket(output).unwrap();
        assert_eq!(result.status(), 204);
    }

    // ===== get_bucket_info =====

    #[test]
    fn from_get_bucket_info_defaults_and_common() {
        let mut request = GetBucketInfoRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        request.set_header("x-oss-extra", "1");
        request.set_parameter("extra-param", "2");

        let input = from_get_bucket_info(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketInfo");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("bucketInfo").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );
        assert_eq!(input.headers.get("x-oss-extra"), Some("1"));
        assert_eq!(
            input.parameters.get("extra-param").map(String::as_str),
            Some("2")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_get_bucket_info_parses_xml() {
        let output = output_with_body(
            "<BucketInfo><Bucket><Name>bucket</Name><Location>oss-cn-hangzhou</Location><StorageClass>Standard</StorageClass><AccessControlList><Grant>private</Grant></AccessControlList><ServerSideEncryptionRule><SSEAlgorithm>None</SSEAlgorithm></ServerSideEncryptionRule><BucketPolicy><LogBucket></LogBucket><LogPrefix></LogPrefix></BucketPolicy></Bucket></BucketInfo>",
        );

        let result = to_get_bucket_info(output).unwrap();
        let info = result.bucket_info.as_ref().unwrap();
        assert_eq!(info.name.as_deref(), Some("bucket"));
        assert_eq!(info.location.as_deref(), Some("oss-cn-hangzhou"));
        assert_eq!(info.storage_class.as_deref(), Some("Standard"));
        assert_eq!(
            info.sse_rule.as_ref().unwrap().sse_algorithm.as_deref(),
            Some("None")
        );
        // Present-but-empty elements stay `Some("")`, absent ones stay `None`.
        let policy = info.bucket_policy.as_ref().unwrap();
        assert_eq!(policy.log_bucket.as_deref(), Some(""));
        assert_eq!(policy.log_prefix.as_deref(), Some(""));
        assert!(info.comment.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_info_empty_body_has_no_info() {
        let output = OperationOutput {
            status: 200,
            ..Default::default()
        };

        let result = to_get_bucket_info(output).unwrap();
        assert!(result.bucket_info.is_none());
    }

    // ===== list_objects =====

    #[test]
    fn from_list_objects_maps_fields() {
        let request = ListObjectsRequest {
            bucket: Some("bucket".to_string()),
            delimiter: Some("/".to_string()),
            marker: Some("marker".to_string()),
            max_keys: Some(100),
            prefix: Some("prefix/".to_string()),
            encoding_type: Some("url".to_string()),
            ..Default::default()
        };

        let input = from_list_objects(&request).unwrap();
        assert_eq!(input.op_name, "ListObjects");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("delimiter").map(String::as_str),
            Some("/")
        );
        assert_eq!(
            input.parameters.get("marker").map(String::as_str),
            Some("marker")
        );
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("100")
        );
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("prefix/")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        // The V1 operation is addressed by the absence of list-type.
        assert!(!input.parameters.contains_key("list-type"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_list_objects_defaults() {
        let request = ListObjectsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_list_objects(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert!(!input.parameters.contains_key("max-keys"));
        assert!(!input.parameters.contains_key("marker"));
    }

    #[test]
    fn from_list_objects_typed_overrides_common_and_defaults() {
        let mut request = ListObjectsRequest {
            bucket: Some("bucket".to_string()),
            marker: Some("typed-marker".to_string()),
            ..Default::default()
        };
        // Query parameter keys are case-sensitive. Common is applied first: the
        // common encoding-type still wins over the SDK default.
        request.set_parameter("encoding-type", "none");

        let input = from_list_objects(&request).unwrap();
        assert_eq!(
            input.parameters.get("marker").map(String::as_str),
            Some("typed-marker")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("none")
        );
    }

    #[test]
    fn to_list_objects_parses_xml_and_decodes() {
        let output = output_with_body(
            "<ListBucketResult><Name>bucket</Name><Prefix>p%2F</Prefix><Marker>m%2F</Marker><NextMarker>n%2F</NextMarker><Delimiter>%2F</Delimiter><MaxKeys>100</MaxKeys><IsTruncated>true</IsTruncated><EncodingType>url</EncodingType><Contents><Key>a%2Fb</Key><LastModified>2024-01-01T00:00:00Z</LastModified><Size>5</Size><Type>Normal</Type></Contents><CommonPrefixes><Prefix>p%2F</Prefix></CommonPrefixes></ListBucketResult>",
        );

        let result = to_list_objects(output).unwrap();
        assert_eq!(result.name(), "bucket");
        assert_eq!(result.prefix(), "p/");
        assert_eq!(result.marker(), "m/");
        assert_eq!(result.next_marker(), "n/");
        assert_eq!(result.delimiter(), "/");
        assert_eq!(result.max_keys(), 100);
        assert!(result.is_truncated());
        assert_eq!(result.encoding_type(), "url");
        assert_eq!(result.contents().len(), 1);
        assert_eq!(result.contents()[0].key.as_deref(), Some("a/b"));
        assert_eq!(result.contents()[0].size, Some(5));
        assert_eq!(result.contents()[0].obj_type.as_deref(), Some("Normal"));
        assert_eq!(
            result.contents()[0]
                .last_modified
                .map(|time| time.to_rfc3339()),
            Some("2024-01-01T00:00:00+00:00".to_string())
        );
        assert_eq!(result.common_prefixes().len(), 1);
        assert_eq!(result.common_prefixes()[0].prefix.as_deref(), Some("p/"));
    }

    #[test]
    fn to_list_objects_missing_values_use_sentinels() {
        let output = output_with_body("<ListBucketResult></ListBucketResult>");

        let result = to_list_objects(output).unwrap();
        assert_eq!(result.name(), "");
        assert_eq!(result.max_keys(), -1);
        assert_eq!(result.next_marker(), "");
        assert!(!result.is_truncated());
        assert!(result.contents().is_empty());
        // The internals still record the absence.
        assert!(result.max_keys.is_none());
        assert!(result.is_truncated.is_none());
    }

    // ===== list_objects_v2 =====

    #[test]
    fn from_list_objects_v2_maps_fields() {
        let request = ListObjectsV2Request {
            bucket: Some("bucket".to_string()),
            delimiter: Some("/".to_string()),
            start_after: Some("start".to_string()),
            continuation_token: Some("token".to_string()),
            max_keys: Some(100),
            prefix: Some("prefix/".to_string()),
            encoding_type: Some("url".to_string()),
            fetch_owner: Some(true),
            ..Default::default()
        };

        let input = from_list_objects_v2(&request).unwrap();
        assert_eq!(input.op_name, "ListObjectsV2");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("list-type").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            input.parameters.get("delimiter").map(String::as_str),
            Some("/")
        );
        assert_eq!(
            input.parameters.get("start-after").map(String::as_str),
            Some("start")
        );
        assert_eq!(
            input
                .parameters
                .get("continuation-token")
                .map(String::as_str),
            Some("token")
        );
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("100")
        );
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("prefix/")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(
            input.parameters.get("fetch-owner").map(String::as_str),
            Some("true")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_list_objects_v2_defaults() {
        let request = ListObjectsV2Request {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_list_objects_v2(&request).unwrap();
        assert_eq!(
            input.parameters.get("list-type").map(String::as_str),
            Some("2")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert!(!input.parameters.contains_key("max-keys"));
        assert!(!input.parameters.contains_key("fetch-owner"));
    }

    #[test]
    fn from_list_objects_v2_typed_overrides_common_and_defaults() {
        let mut request = ListObjectsV2Request {
            bucket: Some("bucket".to_string()),
            max_keys: Some(100),
            prefix: Some("prefix/".to_string()),
            ..Default::default()
        };
        // Query parameter keys are case-sensitive. Common is applied first:
        // the typed max-keys wins over the common value, while the common
        // encoding-type still wins over the SDK default.
        request.set_parameter("max-keys", "200");
        request.set_parameter("encoding-type", "none");

        let input = from_list_objects_v2(&request).unwrap();
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("100")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("none")
        );
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("prefix/")
        );
    }

    #[test]
    fn to_list_objects_v2_parses_xml_and_decodes() {
        let output = output_with_body(
            "<ListBucketResult><Name>bucket</Name><Prefix>p%2F</Prefix><MaxKeys>100</MaxKeys><Delimiter>%2F</Delimiter><ContinuationToken>a%2Fb%3Dc</ContinuationToken><NextContinuationToken>n%2Fb</NextContinuationToken><StartAfter>s%2Fb</StartAfter><IsTruncated>false</IsTruncated><KeyCount>1</KeyCount><EncodingType>url</EncodingType><Contents><Key>a%2Fb</Key><LastModified>2024-01-01T00:00:00Z</LastModified><Size>5</Size></Contents><CommonPrefixes><Prefix>p%2F</Prefix></CommonPrefixes></ListBucketResult>",
        );

        let result = to_list_objects_v2(output).unwrap();
        assert_eq!(result.name(), "bucket");
        assert_eq!(result.max_keys(), 100);
        assert!(!result.is_truncated());
        assert_eq!(result.key_count(), 1);
        assert_eq!(result.encoding_type(), "url");
        assert_eq!(result.prefix(), "p/");
        assert_eq!(result.delimiter(), "/");
        assert_eq!(result.start_after(), "s/b");
        // A continuation token is opaque, but the service escapes it like any
        // other text, so the SDK has to decode it back.
        assert_eq!(result.continuation_token(), "a/b=c");
        assert_eq!(result.next_continuation_token(), "n/b");
        assert_eq!(result.contents().len(), 1);
        assert_eq!(result.contents()[0].key.as_deref(), Some("a/b"));
        assert_eq!(result.contents()[0].size, Some(5));
        assert_eq!(result.common_prefixes().len(), 1);
        assert_eq!(result.common_prefixes()[0].prefix.as_deref(), Some("p/"));
    }

    /// Without the url echo the body is taken as it is: decoding it would corrupt
    /// a key that really contains a percent escape.
    #[test]
    fn to_list_objects_v2_keeps_the_wire_form_without_encoding_type() {
        let output = output_with_body(
            "<ListBucketResult><Name>bucket</Name><Prefix>p%2F</Prefix><Contents><Key>a%2Fb</Key></Contents></ListBucketResult>",
        );

        let result = to_list_objects_v2(output).unwrap();
        assert_eq!(result.encoding_type(), "");
        assert_eq!(result.prefix(), "p%2F");
        assert_eq!(result.contents()[0].key.as_deref(), Some("a%2Fb"));
    }

    #[test]
    fn to_list_objects_v2_missing_values_use_sentinels() {
        let output = output_with_body("<ListBucketResult></ListBucketResult>");

        let result = to_list_objects_v2(output).unwrap();
        assert_eq!(result.name(), "");
        assert_eq!(result.max_keys(), -1);
        assert_eq!(result.key_count(), -1);
        assert!(!result.is_truncated());
        assert_eq!(result.next_continuation_token(), "");
        // The internals still record the absence.
        assert!(result.max_keys.is_none());
        assert!(result.is_truncated.is_none());
    }
}
