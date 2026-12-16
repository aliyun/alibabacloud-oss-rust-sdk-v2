//! Serde for the ListBucketSpaces operation, which lists the bucket spaces of an
//! agentic bucket.

use super::agentic_input;
use crate::agentic::models::{
    ListBucketSpacesRequest, ListBucketSpacesResult, ListBucketSpacesResultXml,
};
use crate::models::ToWire;
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::{OperationInput, OperationOutput};

/// The sub-resource that addresses the bucket spaces of an agentic bucket.
const BUCKET_SPACE: &str = "bucketSpace";

pub(crate) fn from_list_bucket_spaces(
    request: &ListBucketSpacesRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    // The listing is addressed by the parent bucket name.
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "ListBucketSpaces",
        http::Method::GET,
        request.bucket.clone(),
        &[BUCKET_SPACE],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    if let Some(v) = &request.prefix {
        input.parameters.insert("prefix".to_string(), v.to_wire());
    }
    if let Some(v) = &request.continuation_token {
        input
            .parameters
            .insert("continuation-token".to_string(), v.to_wire());
    }
    if let Some(v) = &request.start_after {
        input
            .parameters
            .insert("start-after".to_string(), v.to_wire());
    }
    if let Some(v) = &request.max_keys {
        input.parameters.insert("max-keys".to_string(), v.to_wire());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_bucket_spaces(
    mut output: OperationOutput,
) -> Result<ListBucketSpacesResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = ListBucketSpacesResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        let xml = quick_xml::de::from_str::<ListBucketSpacesResultXml>(&data_str)?;
        result.owner = xml.owner;
        result.bucket_spaces = xml.bucket_spaces;
        result.prefix = xml.prefix;
        result.max_keys = xml.max_keys;
        result.continuation_token = xml.continuation_token;
        result.next_continuation_token = xml.next_continuation_token;
        result.start_after = xml.start_after;
        result.is_truncated = xml.is_truncated;
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Headers, ResponseBody};
    use bytes::Bytes;

    fn sub_resources_of(input: &OperationInput) -> Vec<String> {
        input
            .op_metadata
            .get("SubResource")
            .and_then(|value| value.downcast_ref::<Vec<String>>())
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn from_list_bucket_spaces_maps_the_listing() {
        let request = ListBucketSpacesRequest {
            bucket: Some("my-agentic".to_string()),
            prefix: Some("space-".to_string()),
            continuation_token: Some("token-1".to_string()),
            start_after: Some("space-b".to_string()),
            max_keys: Some(50),
            ..Default::default()
        };

        let input = from_list_bucket_spaces(&request).unwrap();
        assert_eq!(input.op_name, "ListBucketSpaces");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("my-agentic"));
        assert_eq!(
            input.parameters.get("bucketSpace").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("prefix").map(String::as_str),
            Some("space-")
        );
        assert_eq!(
            input.parameters.get("start-after").map(String::as_str),
            Some("space-b")
        );
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("50")
        );
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "bucketSpace"]);
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_list_bucket_spaces_requires_bucket() {
        let err = from_list_bucket_spaces(&ListBucketSpacesRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_list_bucket_spaces_reads_the_listing() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: ResponseBody::Buffered(Bytes::from(
                "<ListBucketSpacesResult><Prefix>space-</Prefix><MaxKeys>2</MaxKeys>\
                 <Owner><ID>123</ID><DisplayName>me</DisplayName></Owner>\
                 <IsTruncated>false</IsTruncated>\
                 <BucketSpaces><BucketSpace><Name>space-a</Name><Location>cn-hangzhou</Location>\
                 <CreationDate>2026-01-01T00:00:00.000Z</CreationDate><StorageClass>IA</StorageClass>\
                 </BucketSpace></BucketSpaces></ListBucketSpacesResult>",
            )),
            ..Default::default()
        };

        let result = to_list_bucket_spaces(output).unwrap();
        assert_eq!(result.prefix(), "space-");
        assert_eq!(result.max_keys(), 2);
        assert!(!result.is_truncated());
        assert_eq!(
            result
                .owner()
                .and_then(|owner| owner.id.as_ref())
                .map(String::as_str),
            Some("123")
        );
        assert_eq!(result.bucket_spaces().len(), 1);
        assert_eq!(result.bucket_spaces()[0].name.as_deref(), Some("space-a"));
        assert_eq!(
            result.bucket_spaces()[0].storage_class.as_deref(),
            Some("IA")
        );
    }

    #[test]
    fn to_list_bucket_spaces_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::new(),
            ..Default::default()
        };

        let result = to_list_bucket_spaces(output).unwrap();
        assert!(result.bucket_spaces().is_empty());
        assert_eq!(result.max_keys(), -1);
        assert!(result.owner().is_none());
    }

    #[test]
    fn to_list_bucket_spaces_reads_only_the_matching_elements() {
        // The deserializer matches elements by name, not by root: a body shaped like an
        // error payload leaves every field unset.
        let output = OperationOutput {
            status: 200,
            headers: Headers::new(),
            body: ResponseBody::Buffered(Bytes::from("<Error><Code>AccessDenied</Code></Error>")),
            ..Default::default()
        };

        let result = to_list_bucket_spaces(output).unwrap();
        assert!(result.bucket_spaces().is_empty());
        assert!(!result.is_truncated());
        assert_eq!(result.prefix(), "");
    }
}
