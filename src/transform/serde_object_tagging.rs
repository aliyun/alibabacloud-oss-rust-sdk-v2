//! Serde for object tagging operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    DeleteObjectTaggingRequest, DeleteObjectTaggingResult, GetObjectTaggingRequest,
    GetObjectTaggingResult, GetObjectTaggingResultXml, PutObjectTaggingRequest,
    PutObjectTaggingResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_object_tagging(
    request: &PutObjectTaggingRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    // The tag set is the whole point of the request, so it is required.
    let tagging = match &request.tagging {
        Some(v) => v,
        None => return Err(new_err_param_required("tagging")),
    };
    let mut input = OperationInput {
        op_name: "PutObjectTagging".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("tagging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // Encode typed properties onto the wire (once).
    if let Some(v) = &request.version_id {
        input.parameters.insert("versionId".to_string(), v.clone());
    }

    // The tag set is the XML body, and Content-MD5 is computed from it; inserted
    // last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("Tagging", tagging)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_object_tagging(
    mut output: OperationOutput,
) -> Result<PutObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutObjectTaggingResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_object_tagging(
    request: &GetObjectTaggingRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "GetObjectTagging".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("tagging", "")]),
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

pub(crate) fn to_get_object_tagging(
    mut output: OperationOutput,
) -> Result<GetObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>> {
    let body_bytes = take_buffered_body(&mut output);
    let mut result = if body_bytes.is_empty() {
        GetObjectTaggingResult::default()
    } else {
        let body_data = String::from_utf8_lossy(&body_bytes);
        let xml: GetObjectTaggingResultXml = quick_xml::de::from_str(&body_data)?;
        GetObjectTaggingResult {
            tags: xml.tag_set.map(|tag_set| tag_set.tags).unwrap_or_default(),
            ..Default::default()
        }
    };

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_object_tagging(
    request: &DeleteObjectTaggingRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    let mut input = OperationInput {
        op_name: "DeleteObjectTagging".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        parameters: params([("tagging", "")]),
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

pub(crate) fn to_delete_object_tagging(
    mut output: OperationOutput,
) -> Result<DeleteObjectTaggingResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteObjectTaggingResult::default();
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

    // ===== put_object_tagging =====

    #[tokio::test]
    async fn from_put_object_tagging_serializes_xml_and_md5() {
        let request = PutObjectTaggingRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            tagging: Some(tagging(&[("k1", "v1"), ("k2", "")])),
            ..Default::default()
        };

        let input = from_put_object_tagging(&request).unwrap();
        assert_eq!(input.op_name, "PutObjectTagging");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        // An empty value serializes self-closed, which the service reads as empty.
        let expected_xml = "<Tagging><TagSet><Tag><Key>k1</Key><Value>v1</Value></Tag><Tag><Key>k2</Key>\
             <Value/></Tag></TagSet></Tagging>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_object_tagging_requires_bucket_key_and_tagging() {
        let err = from_put_object_tagging(&PutObjectTaggingRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutObjectTaggingRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_object_tagging(&request)
            .expect_err("key is required")
            .to_string();
        assert!(err.contains("key"), "{err}");

        let request = PutObjectTaggingRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        };
        let err = from_put_object_tagging(&request)
            .expect_err("tagging is required")
            .to_string();
        assert!(err.contains("tagging"), "{err}");
    }

    #[test]
    fn to_put_object_tagging_reads_headers() {
        let output = output_with_headers([("x-oss-version-id", "version-1")]);
        let result = to_put_object_tagging(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.version_id(), "version-1");
    }

    // ===== get_object_tagging =====

    #[test]
    fn from_get_object_tagging_maps_fields() {
        let request = GetObjectTaggingRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_get_object_tagging(&request).unwrap();
        assert_eq!(input.op_name, "GetObjectTagging");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_get_object_tagging_decodes_tags() {
        let mut output = output_with_body(
            "<Tagging><TagSet><Tag><Key>k1</Key><Value>v1</Value></Tag><Tag><Key>k2</Key><Value>v2</Value></Tag></TagSet></Tagging>",
        );
        output.headers.insert("x-oss-version-id", "version-1");

        let result = to_get_object_tagging(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.version_id(), "version-1");
        assert_eq!(result.tags().len(), 2);
        assert_eq!(result.tags()[0].key.as_deref(), Some("k1"));
        assert_eq!(result.tags()[0].value.as_deref(), Some("v1"));
        assert_eq!(result.tags()[1].key.as_deref(), Some("k2"));

        // A tag round-trips with the shape the service expects.
        let xml = quick_xml::se::to_string_with_root("Tag", &result.tags()[0]).unwrap();
        assert_eq!(xml, "<Tag><Key>k1</Key><Value>v1</Value></Tag>");
    }

    #[test]
    fn to_get_object_tagging_empty_body_and_tagging() {
        let result = to_get_object_tagging(OperationOutput::default()).unwrap();
        assert!(result.tags().is_empty());
        assert_eq!(result.status(), 0);

        // `<Tagging>` without a `<TagSet>` is a valid empty tag set.
        let result = to_get_object_tagging(output_with_body("<Tagging></Tagging>")).unwrap();
        assert!(result.tags().is_empty());
        assert_eq!(result.status(), 200);
    }

    // ===== delete_object_tagging =====

    #[test]
    fn from_delete_object_tagging_maps_fields() {
        let request = DeleteObjectTaggingRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            version_id: Some("version-1".to_string()),
            ..Default::default()
        };

        let input = from_delete_object_tagging(&request).unwrap();
        assert_eq!(input.op_name, "DeleteObjectTagging");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(
            input.parameters.get("tagging").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("versionId").map(String::as_str),
            Some("version-1")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[test]
    fn from_delete_object_tagging_requires_bucket_and_key() {
        let err = from_delete_object_tagging(&DeleteObjectTaggingRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_delete_object_tagging_reads_headers() {
        let output = output_with_headers([("x-oss-version-id", "version-1")]);
        let result = to_delete_object_tagging(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.version_id(), "version-1");
    }
}
