//! Serde for bucket versioning operations.

use super::{
    decode_url_fields, fill_common, is_url_encoding, merge_common, params, require_non_empty,
    take_buffered_body,
};
use crate::Headers;
use crate::models::{
    GetBucketVersioningRequest, GetBucketVersioningResult, ListObjectVersionsRequest,
    ListObjectVersionsResult, ListVersionsResultXml, PutBucketVersioningRequest,
    PutBucketVersioningResult, ToWire, VersioningConfiguration,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_versioning(
    request: &PutBucketVersioningRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The state is the whole point of the request, so the container is required.
    let configuration = match &request.versioning_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("versioning_configuration")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketVersioning".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("versioning", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The state is the XML body, and Content-MD5 is computed from it; inserted
    // last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("VersioningConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_versioning(
    mut output: OperationOutput,
) -> Result<PutBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketVersioningResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_versioning(
    request: &GetBucketVersioningRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketVersioning".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("versioning", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_versioning(
    mut output: OperationOutput,
) -> Result<GetBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketVersioningResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.versioning_configuration = Some(quick_xml::de::from_str::<VersioningConfiguration>(
            &data_str,
        )?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_list_object_versions(
    request: &ListObjectVersionsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "ListObjectVersions".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("versions", ""), ("encoding-type", "url")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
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
    if let Some(key_marker) = &request.key_marker {
        input
            .parameters
            .insert("key-marker".to_string(), key_marker.clone());
    }
    if let Some(version_id_marker) = &request.version_id_marker {
        input
            .parameters
            .insert("version-id-marker".to_string(), version_id_marker.clone());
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
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_object_versions(
    mut output: OperationOutput,
) -> Result<ListObjectVersionsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_data = take_buffered_body(&mut output);
    let mut result = if body_data.is_empty() {
        ListObjectVersionsResult::default()
    } else {
        let data_str = String::from_utf8_lossy(&body_data);
        let xml: ListVersionsResultXml = quick_xml::de::from_str(&data_str)?;
        ListObjectVersionsResult {
            name: xml.name,
            prefix: xml.prefix,
            key_marker: xml.key_marker,
            version_id_marker: xml.version_id_marker,
            next_key_marker: xml.next_key_marker,
            next_version_id_marker: xml.next_version_id_marker,
            max_keys: xml.max_keys,
            delimiter: xml.delimiter,
            is_truncated: xml.is_truncated,
            encoding_type: xml.encoding_type,
            versions: xml.versions,
            delete_markers: xml.delete_markers,
            common_prefixes: xml.common_prefixes,
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // Decode only when the service echoes the url encoding it applied. The
    // version id markers are left alone: a version id is a hex string.
    if is_url_encoding(result.encoding_type()) {
        decode_url_fields(&mut [
            &mut result.prefix,
            &mut result.key_marker,
            &mut result.next_key_marker,
            &mut result.delimiter,
        ]);

        let mut keys: Vec<&mut Option<String>> =
            result.versions.iter_mut().map(|v| &mut v.key).collect();
        decode_url_fields(&mut keys);

        let mut delete_keys: Vec<&mut Option<String>> = result
            .delete_markers
            .iter_mut()
            .map(|marker| &mut marker.key)
            .collect();
        decode_url_fields(&mut delete_keys);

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
    use crate::models::{DeleteMarkerEntry, ObjectVersion};
    use bytes::Bytes;
    use futures_util::StreamExt;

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

    // ===== put_bucket_versioning =====

    #[tokio::test]
    async fn from_put_bucket_versioning_serializes_xml_and_md5() {
        let request = PutBucketVersioningRequest {
            bucket: Some("bucket".to_string()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some("Enabled".to_string()),
            }),
            ..Default::default()
        };

        let input = from_put_bucket_versioning(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketVersioning");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(
            input.parameters.get("versioning").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml =
            "<VersioningConfiguration><Status>Enabled</Status></VersioningConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_bucket_versioning_requires_bucket_and_configuration() {
        let err = from_put_bucket_versioning(&PutBucketVersioningRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketVersioningRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_versioning(&request)
            .expect_err("versioning_configuration is required")
            .to_string();
        assert!(err.contains("versioning_configuration"), "{err}");
    }

    #[test]
    fn to_put_bucket_versioning_reads_status_and_headers() {
        let output = output_with_headers([("x-oss-test", "value")]);
        let result = to_put_bucket_versioning(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-test"), Some("value"));
    }

    // ===== get_bucket_versioning =====

    #[test]
    fn from_get_bucket_versioning_maps_fields() {
        let request = GetBucketVersioningRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_versioning(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketVersioning");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("versioning").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[test]
    fn from_get_bucket_versioning_requires_bucket() {
        let err = from_get_bucket_versioning(&GetBucketVersioningRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_get_bucket_versioning_parses_status() {
        let output = output_with_body(
            "<VersioningConfiguration><Status>Suspended</Status></VersioningConfiguration>",
        );
        let result = to_get_bucket_versioning(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.versioning_status(), "Suspended");
        assert_eq!(
            result
                .versioning_configuration
                .as_ref()
                .and_then(|config| config.status.as_deref()),
            Some("Suspended")
        );
    }

    #[test]
    fn to_get_bucket_versioning_never_configured_and_empty_body() {
        // A bucket on which versioning was never configured answers without a Status.
        let result =
            to_get_bucket_versioning(output_with_body("<VersioningConfiguration/>")).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.versioning_status(), "");
        assert!(result.versioning_configuration.is_some());

        let result = to_get_bucket_versioning(OperationOutput::default()).unwrap();
        assert!(result.versioning_configuration.is_none());
        assert_eq!(result.versioning_status(), "");
        assert_eq!(result.status(), 0);
    }

    // ===== list_object_versions =====

    #[test]
    fn from_list_object_versions_maps_fields() {
        let request = ListObjectVersionsRequest {
            bucket: Some("bucket".to_string()),
            delimiter: Some("/".to_string()),
            key_marker: Some("marker-key".to_string()),
            version_id_marker: Some("marker-version".to_string()),
            max_keys: Some(10),
            prefix: Some("dir/".to_string()),
            encoding_type: Some("url".to_string()),
            ..Default::default()
        };

        let input = from_list_object_versions(&request).unwrap();
        assert_eq!(input.op_name, "ListObjectVersions");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("versions").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("delimiter").map(String::as_str),
            Some("/")
        );
        assert_eq!(
            input.parameters.get("key-marker").map(String::as_str),
            Some("marker-key")
        );
        assert_eq!(
            input
                .parameters
                .get("version-id-marker")
                .map(String::as_str),
            Some("marker-version")
        );
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("10")
        );
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("dir/")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[test]
    fn from_list_object_versions_defaults() {
        let request = ListObjectVersionsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_list_object_versions(&request).unwrap();
        // The SDK asks for url encoding even when the caller says nothing.
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(input.parameters.get("prefix"), None);
        assert_eq!(input.parameters.get("max-keys"), None);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
    }

    #[test]
    fn from_list_object_versions_typed_overrides_common() {
        let mut request = ListObjectVersionsRequest {
            bucket: Some("bucket".to_string()),
            prefix: Some("typed/".to_string()),
            ..Default::default()
        };
        request.set_parameter("prefix", "common/");
        request.set_parameter("key-marker", "common-marker");

        let input = from_list_object_versions(&request).unwrap();
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("typed/")
        );
        // A common-only parameter still reaches the wire.
        assert_eq!(
            input.parameters.get("key-marker").map(String::as_str),
            Some("common-marker")
        );
    }

    #[test]
    fn from_list_object_versions_requires_bucket() {
        let err = from_list_object_versions(&ListObjectVersionsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_list_object_versions_parses_xml_and_decodes() {
        let output = output_with_body(
            "<ListVersionsResult><Name>bucket</Name><Prefix>dir%2F</Prefix><KeyMarker>a%2Fb</KeyMarker>\
             <VersionIdMarker>v1</VersionIdMarker><NextKeyMarker>c%2Fd</NextKeyMarker>\
             <NextVersionIdMarker>v2</NextVersionIdMarker><MaxKeys>2</MaxKeys><Delimiter>%2F</Delimiter>\
             <IsTruncated>true</IsTruncated><EncodingType>url</EncodingType>\
             <Version><Key>dir%2Fone.txt</Key><VersionId>1</VersionId><IsLatest>false</IsLatest>\
             <LastModified>2024-01-02T03:04:05.000Z</LastModified><ETag>\"etag-1\"</ETag><Size>10</Size>\
             <StorageClass>Standard</StorageClass><Owner><ID>owner-1</ID></Owner></Version>\
             <DeleteMarker><Key>dir%2Ftwo.txt</Key><VersionId>2</VersionId><IsLatest>true</IsLatest>\
             <LastModified>2024-01-02T03:04:06.000Z</LastModified></DeleteMarker>\
             <CommonPrefixes><Prefix>dir%2Fsub%2F</Prefix></CommonPrefixes></ListVersionsResult>",
        );
        let result = to_list_object_versions(output).unwrap();

        assert_eq!(result.status(), 200);
        assert_eq!(result.name(), "bucket");
        assert_eq!(result.prefix(), "dir/");
        assert_eq!(result.key_marker(), "a/b");
        // Version IDs are opaque tokens and are never encoded.
        assert_eq!(result.version_id_marker(), "v1");
        assert_eq!(result.next_key_marker(), "c/d");
        assert_eq!(result.next_version_id_marker(), "v2");
        assert_eq!(result.max_keys(), 2);
        assert_eq!(result.delimiter(), "/");
        assert!(result.is_truncated());
        assert_eq!(result.encoding_type(), "url");

        assert_eq!(result.versions().len(), 1);
        let version: &ObjectVersion = &result.versions()[0];
        assert_eq!(version.key.as_deref(), Some("dir/one.txt"));
        assert_eq!(version.version_id.as_deref(), Some("1"));
        assert_eq!(version.is_latest, Some(false));
        assert_eq!(version.etag.as_deref(), Some("\"etag-1\""));
        assert_eq!(version.size, Some(10));
        assert_eq!(version.storage_class.as_deref(), Some("Standard"));
        assert_eq!(
            version.owner.as_ref().and_then(|o| o.id.as_deref()),
            Some("owner-1")
        );
        assert_eq!(
            version
                .last_modified
                .map(|v| v.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
                .unwrap_or_default(),
            "2024-01-02T03:04:05Z"
        );

        assert_eq!(result.delete_markers().len(), 1);
        let marker: &DeleteMarkerEntry = &result.delete_markers()[0];
        assert_eq!(marker.key.as_deref(), Some("dir/two.txt"));
        assert_eq!(marker.version_id.as_deref(), Some("2"));
        assert_eq!(marker.is_latest, Some(true));

        assert_eq!(result.common_prefixes().len(), 1);
        assert_eq!(
            result.common_prefixes()[0].prefix.as_deref(),
            Some("dir/sub/")
        );
    }

    #[test]
    fn to_list_object_versions_empty_body() {
        let result = to_list_object_versions(OperationOutput::default()).unwrap();
        assert_eq!(result.status(), 0);
        assert_eq!(result.max_keys(), -1);
        assert!(!result.is_truncated());
        assert!(result.versions().is_empty());
        assert!(result.delete_markers().is_empty());
        assert!(result.common_prefixes().is_empty());
    }
}
