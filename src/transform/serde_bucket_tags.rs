//! Serde for bucket tags operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    DeleteBucketTagsRequest, DeleteBucketTagsResult, GetBucketTagsRequest, GetBucketTagsResult,
    GetBucketTagsResultXml, PutBucketTagsRequest, PutBucketTagsResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_tags(
    request: &PutBucketTagsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The tag set is the whole point of the request, so it is required.
    let tagging = match &request.tagging {
        Some(v) => v,
        None => return Err(new_err_param_required("tagging")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketTags".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("tagging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The tag set is the XML body, and Content-MD5 is computed from it; inserted
    // last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("Tagging", tagging)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_tags(
    mut output: OperationOutput,
) -> Result<PutBucketTagsResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketTagsResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_tags(
    request: &GetBucketTagsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketTags".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("tagging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_tags(
    mut output: OperationOutput,
) -> Result<GetBucketTagsResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let mut result = if body_bytes.is_empty() {
        GetBucketTagsResult::default()
    } else {
        let body_data = String::from_utf8_lossy(&body_bytes);
        let xml: GetBucketTagsResultXml = quick_xml::de::from_str(&body_data)?;
        GetBucketTagsResult {
            tags: xml.tag_set.map(|tag_set| tag_set.tags).unwrap_or_default(),
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_bucket_tags(
    request: &DeleteBucketTagsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteBucketTags".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        parameters: params([("tagging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket_tags(
    mut output: OperationOutput,
) -> Result<DeleteBucketTagsResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketTagsResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{Tag, TagSet, Tagging};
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

    fn tagging(pairs: &[(&str, &str)]) -> Tagging {
        Tagging {
            tag_set: Some(TagSet {
                tags: pairs
                    .iter()
                    .map(|(key, value)| Tag {
                        key: Some((*key).to_string()),
                        value: Some((*value).to_string()),
                    })
                    .collect(),
            }),
        }
    }

    // ===== put_bucket_tags =====

    #[tokio::test]
    async fn from_put_bucket_tags_serializes_xml_and_md5() {
        let request = PutBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            tagging: Some(tagging(&[("k1", "v1"), ("k2", "")])),
            ..Default::default()
        };

        let input = from_put_bucket_tags(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketTags");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        // An empty value serializes self-closed, which the service reads as empty.
        let expected_xml = "<Tagging><TagSet><Tag><Key>k1</Key><Value>v1</Value></Tag><Tag><Key>k2</Key><Value/></Tag></TagSet></Tagging>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_tags_carries_an_empty_tag_set() {
        let request = PutBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            tagging: Some(Tagging::default()),
            ..Default::default()
        };

        let input = from_put_bucket_tags(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the judgement about a
        // body without tags to the service.
        let expected_xml = "<Tagging/>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_bucket_tags_requires_bucket_and_tagging() {
        let err = from_put_bucket_tags(&PutBucketTagsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_tags(&request)
            .expect_err("the tag set is required")
            .to_string();
        assert!(err.contains("tagging"), "{err}");
    }

    #[tokio::test]
    async fn from_put_bucket_tags_escapes_the_tag_text() {
        let request = PutBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            tagging: Some(tagging(&[("k&1", "a<b>]")])),
            ..Default::default()
        };

        let input = from_put_bucket_tags(&request).unwrap();
        let body = String::from_utf8(drain_input_body(&input).await).unwrap();
        assert!(body.contains("<Key>k&amp;1</Key>"), "{body}");
        assert!(body.contains("<Value>a&lt;b&gt;]</Value>"), "{body}");
    }

    // ===== get_bucket_tags =====

    #[test]
    fn from_get_bucket_tags_maps_the_subresource() {
        let request = GetBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_tags(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketTags");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_tags_requires_bucket() {
        let err = from_get_bucket_tags(&GetBucketTagsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_get_bucket_tags_decodes_tags() {
        let output = output_with_body(
            "<Tagging><TagSet><Tag><Key>k1</Key><Value>v1</Value></Tag><Tag><Key>k2</Key><Value/></Tag></TagSet></Tagging>",
        );

        let result = to_get_bucket_tags(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.tags().len(), 2);
        assert_eq!(result.tags()[0].key.as_deref(), Some("k1"));
        assert_eq!(result.tags()[0].value.as_deref(), Some("v1"));
        assert_eq!(result.tags()[1].key.as_deref(), Some("k2"));
        assert_eq!(result.tags()[1].value.as_deref(), Some(""));
    }

    #[test]
    fn to_get_bucket_tags_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the elements.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Tagging>\n  <TagSet>\n    \
             <Tag><Key>k1</Key><Value>v1</Value></Tag>\n  </TagSet>\n</Tagging>\n",
        );

        let result = to_get_bucket_tags(output).unwrap();
        assert_eq!(result.tags().len(), 1);
        assert_eq!(result.tags()[0].key.as_deref(), Some("k1"));
    }

    #[test]
    fn to_get_bucket_tags_empty_body_and_tagging() {
        let result = to_get_bucket_tags(OperationOutput::default()).unwrap();
        assert!(result.tags().is_empty());
        assert_eq!(result.status(), 0);

        // `<Tagging>` without a `<TagSet>` is what an untagged bucket answers, and it
        // is a valid empty tag set rather than an error.
        let result = to_get_bucket_tags(output_with_body("<Tagging></Tagging>")).unwrap();
        assert!(result.tags().is_empty());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_tags_rejects_malformed_xml() {
        let output = output_with_body("<Tagging><TagSet>");

        let err = to_get_bucket_tags(output).expect_err("the body is malformed");
        assert!(err.to_string().contains("ill-formed"), "{err}");
    }

    // ===== delete_bucket_tags =====

    #[test]
    fn from_delete_bucket_tags_maps_the_subresource() {
        let request = DeleteBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_bucket_tags(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucketTags");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    /// The subresource doubles as the list of keys to remove, and the operation has no
    /// typed field for it, so the extension bag is the way to reach it: the common
    /// parameter replaces the empty value the operation defaults to.
    #[test]
    fn from_delete_bucket_tags_carries_key_selection_from_the_extension_bag() {
        let mut request = DeleteBucketTagsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        request.set_parameter("tagging", "k1,k3");

        let input = from_delete_bucket_tags(&request).unwrap();
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("k1,k3")
        );
    }

    #[test]
    fn from_delete_bucket_tags_requires_bucket() {
        let err = from_delete_bucket_tags(&DeleteBucketTagsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_and_delete_bucket_tags_keep_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);
        let result = to_put_bucket_tags(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));

        let output = output_with_headers([("x-oss-request-id", "id-5678")]);
        let result = to_delete_bucket_tags(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-5678"));
    }
}
