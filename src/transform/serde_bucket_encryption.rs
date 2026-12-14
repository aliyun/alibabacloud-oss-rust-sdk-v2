//! Serde for bucket encryption operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    DeleteBucketEncryptionRequest, DeleteBucketEncryptionResult, GetBucketEncryptionRequest,
    GetBucketEncryptionResult, PutBucketEncryptionRequest, PutBucketEncryptionResult,
    ServerSideEncryptionRule,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_encryption(
    request: &PutBucketEncryptionRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The rule is the whole point of the request, so it is required.
    let rule = match &request.server_side_encryption_rule {
        Some(v) => v,
        None => return Err(new_err_param_required("server_side_encryption_rule")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketEncryption".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("encryption", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The rule is the XML body, and Content-MD5 is computed from it; inserted last
    // so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("ServerSideEncryptionRule", rule)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_encryption(
    mut output: OperationOutput,
) -> Result<PutBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketEncryptionResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_encryption(
    request: &GetBucketEncryptionRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketEncryption".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("encryption", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_encryption(
    mut output: OperationOutput,
) -> Result<GetBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketEncryptionResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.server_side_encryption_rule = Some(quick_xml::de::from_str::<
            ServerSideEncryptionRule,
        >(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_bucket_encryption(
    request: &DeleteBucketEncryptionRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteBucketEncryption".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        parameters: params([("encryption", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket_encryption(
    mut output: OperationOutput,
) -> Result<DeleteBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketEncryptionResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ApplyServerSideEncryptionByDefault;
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

    fn rule(
        sse_algorithm: Option<&str>,
        kms_master_key_id: Option<&str>,
        kms_data_encryption: Option<&str>,
    ) -> ServerSideEncryptionRule {
        ServerSideEncryptionRule {
            apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                sse_algorithm: sse_algorithm.map(str::to_string),
                kms_master_key_id: kms_master_key_id.map(str::to_string),
                kms_data_encryption: kms_data_encryption.map(str::to_string),
            }),
        }
    }

    #[tokio::test]
    async fn from_put_bucket_encryption_serializes_xml_and_md5() {
        let request = PutBucketEncryptionRequest {
            bucket: Some("bucket".to_string()),
            server_side_encryption_rule: Some(rule(Some("KMS"), Some("key-id-1234"), Some("SM4"))),
            ..Default::default()
        };

        let input = from_put_bucket_encryption(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketEncryption");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("encryption").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        // The elements keep the order the service documents.
        let expected_xml = "<ServerSideEncryptionRule>\
             <ApplyServerSideEncryptionByDefault>\
             <SSEAlgorithm>KMS</SSEAlgorithm>\
             <KMSMasterKeyID>key-id-1234</KMSMasterKeyID>\
             <KMSDataEncryption>SM4</KMSDataEncryption>\
             </ApplyServerSideEncryptionByDefault></ServerSideEncryptionRule>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_encryption_skips_the_unset_fields() {
        let request = PutBucketEncryptionRequest {
            bucket: Some("bucket".to_string()),
            server_side_encryption_rule: Some(rule(Some("AES256"), None, None)),
            ..Default::default()
        };

        let input = from_put_bucket_encryption(&request).unwrap();
        // The KMS elements belong to a different algorithm, so they carry no element.
        let expected_xml = "<ServerSideEncryptionRule>\
             <ApplyServerSideEncryptionByDefault><SSEAlgorithm>AES256</SSEAlgorithm>\
             </ApplyServerSideEncryptionByDefault></ServerSideEncryptionRule>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[tokio::test]
    async fn from_put_bucket_encryption_carries_an_empty_rule() {
        let request = PutBucketEncryptionRequest {
            bucket: Some("bucket".to_string()),
            server_side_encryption_rule: Some(ServerSideEncryptionRule::default()),
            ..Default::default()
        };

        let input = from_put_bucket_encryption(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the rejection of a rule
        // without an algorithm to the service, which answers MalformedXML.
        let expected_xml = "<ServerSideEncryptionRule/>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_bucket_encryption_requires_bucket_and_rule() {
        let err = from_put_bucket_encryption(&PutBucketEncryptionRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketEncryptionRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_encryption(&request)
            .expect_err("the rule is required")
            .to_string();
        assert!(err.contains("server_side_encryption_rule"), "{err}");
    }

    #[test]
    fn from_get_bucket_encryption_maps_the_subresource() {
        let request = GetBucketEncryptionRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_encryption(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketEncryption");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("encryption").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_encryption_requires_bucket() {
        let err = from_get_bucket_encryption(&GetBucketEncryptionRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_delete_bucket_encryption_maps_the_subresource() {
        let request = DeleteBucketEncryptionRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_bucket_encryption(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucketEncryption");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("encryption").map(String::as_str),
            Some("")
        );
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_bucket_encryption_requires_bucket() {
        let err = from_delete_bucket_encryption(&DeleteBucketEncryptionRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_encryption_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_encryption(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_delete_bucket_encryption_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_delete_bucket_encryption(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_encryption_parses_the_nested_rule() {
        let output = output_with_body(
            "<ServerSideEncryptionRule>\
               <ApplyServerSideEncryptionByDefault>\
                 <SSEAlgorithm>KMS</SSEAlgorithm>\
                 <KMSMasterKeyID>key-id-1234</KMSMasterKeyID>\
                 <KMSDataEncryption>SM4</KMSDataEncryption>\
               </ApplyServerSideEncryptionByDefault>\
             </ServerSideEncryptionRule>",
        );

        let result = to_get_bucket_encryption(output).unwrap();
        let by_default = result
            .server_side_encryption_rule
            .as_ref()
            .expect("a rule body")
            .apply_server_side_encryption_by_default
            .as_ref()
            .expect("the default rule");
        assert_eq!(by_default.sse_algorithm.as_deref(), Some("KMS"));
        assert_eq!(by_default.kms_master_key_id.as_deref(), Some("key-id-1234"));
        assert_eq!(by_default.kms_data_encryption.as_deref(), Some("SM4"));
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_encryption_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the elements,
        // and an element the algorithm does not use can arrive empty rather than absent.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<ServerSideEncryptionRule>\n  \
             <ApplyServerSideEncryptionByDefault>\n    <SSEAlgorithm>AES256</SSEAlgorithm>\n    \
             <KMSMasterKeyID></KMSMasterKeyID>\n  </ApplyServerSideEncryptionByDefault>\n\
             </ServerSideEncryptionRule>\n",
        );

        let result = to_get_bucket_encryption(output).unwrap();
        let by_default = result
            .server_side_encryption_rule
            .as_ref()
            .expect("a rule body")
            .apply_server_side_encryption_by_default
            .as_ref()
            .expect("the default rule");
        assert_eq!(by_default.sse_algorithm.as_deref(), Some("AES256"));
        assert_eq!(by_default.kms_master_key_id.as_deref(), Some(""));
        assert_eq!(by_default.kms_data_encryption, None);
    }

    #[test]
    fn to_get_bucket_encryption_reads_the_elements_in_any_order() {
        // The service answers with the elements in its own order, which is not the
        // order the request body documents.
        let output = output_with_body(
            "<ServerSideEncryptionRule><ApplyServerSideEncryptionByDefault>\
             <KMSDataEncryption>SM4</KMSDataEncryption><SSEAlgorithm>KMS</SSEAlgorithm>\
             <KMSMasterKeyID>key-id-1234</KMSMasterKeyID>\
             </ApplyServerSideEncryptionByDefault></ServerSideEncryptionRule>",
        );

        let result = to_get_bucket_encryption(output).unwrap();
        let by_default = result
            .server_side_encryption_rule
            .as_ref()
            .expect("a rule body")
            .apply_server_side_encryption_by_default
            .as_ref()
            .expect("the default rule");
        assert_eq!(by_default.sse_algorithm.as_deref(), Some("KMS"));
        assert_eq!(by_default.kms_master_key_id.as_deref(), Some("key-id-1234"));
        assert_eq!(by_default.kms_data_encryption.as_deref(), Some("SM4"));
    }

    #[test]
    fn to_get_bucket_encryption_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_encryption(output).unwrap();
        assert!(result.server_side_encryption_rule.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_encryption_rejects_malformed_xml() {
        let output = output_with_body("<ServerSideEncryptionRule>");

        let err = to_get_bucket_encryption(output).expect_err("the body is malformed");
        assert!(
            err.to_string().contains("ServerSideEncryptionRule"),
            "{err}"
        );
    }
}
