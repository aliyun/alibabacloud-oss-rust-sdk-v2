//! Serde for service operations.

use super::{fill_common, merge_common, params};
use crate::client::BodyDataReader;
use crate::models::{ListBucketsRequest, ListBucketsResult, ListBucketsResultXml, ToWire};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::Headers;
use crate::{OperationInput, OperationOutput};

pub(crate) fn from_list_buckets(
    request: &ListBucketsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let mut input = OperationInput {
        op_name: "ListBuckets".to_string(),
        method: http::Method::GET,
        // Set encoding-type=url by default
        parameters: params([("encoding-type", "url")]),
        headers: Headers::from_iter([("Content-Type", "application/octet-stream")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.resource_group_id {
        input.headers.insert("x-oss-resource-group-id", v);
    }
    if let Some(v) = &request.marker {
        input.parameters.insert("marker".to_string(), v.clone());
    }
    if let Some(v) = &request.max_keys {
        input.parameters.insert("max-keys".to_string(), v.to_wire());
    }
    if let Some(v) = &request.prefix {
        input.parameters.insert("prefix".to_string(), v.clone());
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

pub(crate) async fn to_list_buckets(
    mut output: OperationOutput,
) -> Result<ListBucketsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = output.get_all_data().await?;
    let body_data = String::from_utf8_lossy(&body_bytes);
    let xml: ListBucketsResultXml = quick_xml::de::from_str(&body_data)?;
    let mut result = ListBucketsResult {
        prefix: xml.prefix,
        marker: xml.marker,
        max_keys: xml.max_keys,
        is_truncated: xml.is_truncated,
        next_marker: xml.next_marker,
        owner: xml.owner,
        buckets: xml.buckets,
        ..Default::default()
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    // Decode prefix after XML deserialization
    if let Some(ref mut prefix) = result.prefix {
        *prefix = urlencoding::decode(prefix)
            .unwrap_or_else(|_| std::borrow::Cow::Borrowed(prefix))
            .to_string();
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;

    #[test]
    fn from_list_buckets_maps_fields() {
        let request = ListBucketsRequest {
            marker: Some("marker".to_string()),
            max_keys: Some(100),
            prefix: Some("prefix-".to_string()),
            encoding_type: Some("url".to_string()),
            resource_group_id: Some("rg-1".to_string()),
            ..Default::default()
        };

        let input = from_list_buckets(&request).unwrap();
        assert_eq!(input.op_name, "ListBuckets");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket, None);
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
            Some("prefix-")
        );
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(input.headers.get("x-oss-resource-group-id"), Some("rg-1"));
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_list_buckets_defaults() {
        let request = ListBucketsRequest::default();

        let input = from_list_buckets(&request).unwrap();
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert!(!input.parameters.contains_key("marker"));
        assert!(!input.parameters.contains_key("max-keys"));
        assert_eq!(input.headers.get("x-oss-resource-group-id"), None);
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_list_buckets_typed_overrides_common_case_insensitive() {
        let mut request = ListBucketsRequest {
            resource_group_id: Some("rg-typed".to_string()),
            ..Default::default()
        };
        // Different case, but header names normalize at merge time. Common is
        // applied first, then the typed property wins.
        request.set_header("X-Oss-Resource-Group-Id", "rg-common");

        let input = from_list_buckets(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-resource-group-id"),
            Some("rg-typed")
        );
    }

    #[test]
    fn from_list_buckets_custom_query_case_sensitive() {
        let mut request = ListBucketsRequest::default();
        request.set_parameter("Encoding-Type", "URL");

        let input = from_list_buckets(&request).unwrap();
        // Query keys are case-sensitive: the SDK default "encoding-type" stays,
        // and the user's "Encoding-Type" is a separate key.
        assert_eq!(
            input.parameters.get("encoding-type").map(String::as_str),
            Some("url")
        );
        assert_eq!(
            input.parameters.get("Encoding-Type").map(String::as_str),
            Some("URL")
        );
    }

    #[tokio::test]
    async fn to_list_buckets_parses_xml_and_decodes_prefix() {
        let output = OperationOutput {
            status: 200,
            body: Some(Box::pin(futures_util::stream::once(async {
                Ok(Bytes::from_static(
                    b"<ListAllMyBucketsResult><Prefix>p%2F</Prefix><Marker>marker</Marker><MaxKeys>100</MaxKeys><IsTruncated>false</IsTruncated><Buckets><Bucket><Name>b1</Name><Location>oss-cn-hangzhou</Location><CreationDate>2024-01-01T00:00:00Z</CreationDate></Bucket></Buckets></ListAllMyBucketsResult>",
                ))
            }))),
            ..Default::default()
        };

        let result = to_list_buckets(output).await.unwrap();
        assert_eq!(result.prefix(), "p/");
        assert_eq!(result.marker(), "marker");
        assert_eq!(result.max_keys(), 100);
        assert!(!result.is_truncated());
        assert_eq!(result.buckets().len(), 1);
        assert_eq!(result.buckets()[0].name.as_deref(), Some("b1"));
        assert_eq!(
            result.buckets()[0].location.as_deref(),
            Some("oss-cn-hangzhou")
        );
        assert_eq!(result.status(), 200);
    }
}
