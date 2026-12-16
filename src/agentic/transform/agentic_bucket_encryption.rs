//! Serde for the agentic bucket encryption operations.

use super::agentic_input;
use crate::agentic::models::{
    DeleteAgenticBucketEncryptionRequest, DeleteAgenticBucketEncryptionResult,
    GetAgenticBucketEncryptionRequest, GetAgenticBucketEncryptionResult,
    PutAgenticBucketEncryptionRequest, PutAgenticBucketEncryptionResult,
};
use crate::models::ServerSideEncryptionRule;
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

/// The sub-resource that addresses the encryption setting of an agentic bucket.
const ENCRYPTION: &str = "encryption";

pub(crate) fn from_put_agentic_bucket_encryption(
    request: &PutAgenticBucketEncryptionRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The rule is required.
    let rule = match &request.server_side_encryption_rule {
        Some(v) => v,
        None => return Err(new_err_param_required("server_side_encryption_rule")),
    };
    let mut input = agentic_input(
        "PutAgenticBucketEncryption",
        http::Method::PUT,
        request.bucket.clone(),
        &[ENCRYPTION],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The rule is the XML body, nested under `<ApplyServerSideEncryptionByDefault>`,
    // and Content-MD5 is computed from it and inserted last.
    let xml_body = quick_xml::se::to_string_with_root("ServerSideEncryptionRule", rule)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_encryption(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketEncryptionResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket_encryption(
    request: &GetAgenticBucketEncryptionRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucketEncryption",
        http::Method::GET,
        request.bucket.clone(),
        &[ENCRYPTION],
        "application/xml",
    );

    // Common extension first (GetAgenticBucketEncryption has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket_encryption(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketEncryptionResult::default();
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

pub(crate) fn from_delete_agentic_bucket_encryption(
    request: &DeleteAgenticBucketEncryptionRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "DeleteAgenticBucketEncryption",
        http::Method::DELETE,
        request.bucket.clone(),
        &[ENCRYPTION],
        "application/xml",
    );

    // Common extension first (DeleteAgenticBucketEncryption has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_agentic_bucket_encryption(
    mut output: OperationOutput,
) -> Result<DeleteAgenticBucketEncryptionResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteAgenticBucketEncryptionResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ApplyServerSideEncryptionByDefault;
    use crate::{Headers, ResponseBody};
    use bytes::Bytes;
    use futures_util::StreamExt;

    async fn drain_input_body(input: &OperationInput) -> Vec<u8> {
        let mut stream = input.body.as_ref().unwrap().span_source();
        let mut data = Vec::new();
        while let Some(chunk) = stream.next().await {
            data.extend_from_slice(&chunk.unwrap());
        }
        data
    }

    fn sub_resources_of(input: &OperationInput) -> Vec<String> {
        input
            .op_metadata
            .get("SubResource")
            .and_then(|value| value.downcast_ref::<Vec<String>>())
            .cloned()
            .unwrap_or_default()
    }

    #[tokio::test]
    async fn from_put_agentic_bucket_encryption_serializes_the_nested_rule() {
        let request = PutAgenticBucketEncryptionRequest {
            bucket: Some("my-agentic".to_string()),
            server_side_encryption_rule: Some(ServerSideEncryptionRule {
                apply_server_side_encryption_by_default: Some(ApplyServerSideEncryptionByDefault {
                    sse_algorithm: Some("AES256".to_string()),
                    kms_master_key_id: None,
                    kms_data_encryption: None,
                }),
            }),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_encryption(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketEncryption");
        assert_eq!(
            input.parameters.get("encryption").map(String::as_str),
            Some("")
        );
        assert_eq!(
            input.parameters.get("agenticBucket").map(String::as_str),
            Some("")
        );
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "encryption"]);

        let expected_xml = "<ServerSideEncryptionRule><ApplyServerSideEncryptionByDefault>\
             <SSEAlgorithm>AES256</SSEAlgorithm></ApplyServerSideEncryptionByDefault>\
             </ServerSideEncryptionRule>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_agentic_bucket_encryption_requires_bucket_and_rule() {
        let err = from_put_agentic_bucket_encryption(&PutAgenticBucketEncryptionRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutAgenticBucketEncryptionRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };
        let err = from_put_agentic_bucket_encryption(&request)
            .expect_err("the rule is required")
            .to_string();
        assert!(err.contains("server_side_encryption_rule"), "{err}");
    }

    #[test]
    fn from_get_agentic_bucket_encryption_maps_the_wire_shape() {
        let request = GetAgenticBucketEncryptionRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket_encryption(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucketEncryption");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("encryption").map(String::as_str),
            Some("")
        );
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_agentic_bucket_encryption_maps_the_wire_shape() {
        let request = DeleteAgenticBucketEncryptionRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_delete_agentic_bucket_encryption(&request).unwrap();
        assert_eq!(input.op_name, "DeleteAgenticBucketEncryption");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "encryption"]);
    }

    #[test]
    fn to_get_agentic_bucket_encryption_reads_the_rule() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: ResponseBody::Buffered(Bytes::from(
                "<ServerSideEncryptionRule><ApplyServerSideEncryptionByDefault>\
                 <SSEAlgorithm>KMS</SSEAlgorithm><KMSMasterKeyID>key-1</KMSMasterKeyID>\
                 </ApplyServerSideEncryptionByDefault></ServerSideEncryptionRule>",
            )),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_encryption(output).unwrap();
        assert_eq!(
            result
                .server_side_encryption_rule
                .as_ref()
                .and_then(|rule| rule.apply_server_side_encryption_by_default.as_ref())
                .and_then(|by_default| by_default.kms_master_key_id.as_ref())
                .map(String::as_str),
            Some("key-1")
        );
    }

    #[test]
    fn to_get_agentic_bucket_encryption_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_encryption(output).unwrap();
        assert!(result.server_side_encryption_rule.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_write_results_keep_the_response_only() {
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        assert_eq!(
            to_put_agentic_bucket_encryption(output).unwrap().status(),
            204
        );
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(
            to_delete_agentic_bucket_encryption(output)
                .unwrap()
                .status(),
            204
        );
    }
}
