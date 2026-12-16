//! Serde for the agentic bucket policy operations, which carry a JSON document
//! rather than an XML body.

use super::agentic_input;
use crate::agentic::models::{
    DeleteAgenticBucketPolicyRequest, DeleteAgenticBucketPolicyResult,
    GetAgenticBucketPolicyRequest, GetAgenticBucketPolicyResult, PutAgenticBucketPolicyRequest,
    PutAgenticBucketPolicyResult,
};
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

/// The sub-resource that addresses the policy of an agentic bucket.
const POLICY: &str = "policy";

pub(crate) fn from_put_agentic_bucket_policy(
    request: &PutAgenticBucketPolicyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The policy document is required.
    let body = match &request.body {
        Some(v) => v,
        None => return Err(new_err_param_required("body")),
    };
    let mut input = agentic_input(
        "PutAgenticBucketPolicy",
        http::Method::PUT,
        request.bucket.clone(),
        &[POLICY],
        "application/json",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The document is carried verbatim; Content-MD5 of it is inserted last.
    let md5 = calc_content_md5(body.as_bytes());
    input.body = Some(RequestBody::from_string(body.clone()));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_policy(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketPolicyResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket_policy(
    request: &GetAgenticBucketPolicyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucketPolicy",
        http::Method::GET,
        request.bucket.clone(),
        &[POLICY],
        "application/xml",
    );

    // Common extension first (GetAgenticBucketPolicy has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket_policy(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketPolicyResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        // The body is handed back verbatim, including the parts the SDK does not
        // model.
        result.body = Some(String::from_utf8_lossy(&body_data).into_owned());
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_agentic_bucket_policy(
    request: &DeleteAgenticBucketPolicyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "DeleteAgenticBucketPolicy",
        http::Method::DELETE,
        request.bucket.clone(),
        &[POLICY],
        "application/xml",
    );

    // Common extension first (DeleteAgenticBucketPolicy has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_agentic_bucket_policy(
    mut output: OperationOutput,
) -> Result<DeleteAgenticBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteAgenticBucketPolicyResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Headers;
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

    const POLICY_DOCUMENT: &str = r#"{"Version":"1","Statement":[]}"#;

    #[tokio::test]
    async fn from_put_agentic_bucket_policy_carries_the_document_verbatim() {
        let request = PutAgenticBucketPolicyRequest {
            bucket: Some("my-agentic".to_string()),
            body: Some(POLICY_DOCUMENT.to_string()),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_policy(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketPolicy");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.headers.get("Content-Type"), Some("application/json"));
        assert_eq!(input.parameters.get("policy").map(String::as_str), Some(""));
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "policy"]);
        assert_eq!(drain_input_body(&input).await, POLICY_DOCUMENT.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(POLICY_DOCUMENT.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_agentic_bucket_policy_requires_bucket_and_document() {
        let err = from_put_agentic_bucket_policy(&PutAgenticBucketPolicyRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutAgenticBucketPolicyRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };
        let err = from_put_agentic_bucket_policy(&request)
            .expect_err("the document is required")
            .to_string();
        assert!(err.contains("body"), "{err}");
    }

    #[test]
    fn from_get_agentic_bucket_policy_maps_the_wire_shape() {
        let request = GetAgenticBucketPolicyRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket_policy(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucketPolicy");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_agentic_bucket_policy_maps_the_wire_shape() {
        let request = DeleteAgenticBucketPolicyRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_delete_agentic_bucket_policy(&request).unwrap();
        assert_eq!(input.op_name, "DeleteAgenticBucketPolicy");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "policy"]);
    }

    #[test]
    fn to_get_agentic_bucket_policy_reads_the_document_verbatim() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: crate::ResponseBody::Buffered(POLICY_DOCUMENT.as_bytes().to_vec().into()),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_policy(output).unwrap();
        assert_eq!(result.body.as_deref(), Some(POLICY_DOCUMENT));
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_agentic_bucket_policy_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_policy(output).unwrap();
        assert!(result.body.is_none());
    }

    #[test]
    fn to_write_results_keep_the_response_only() {
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        assert_eq!(to_put_agentic_bucket_policy(output).unwrap().status(), 204);
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(
            to_delete_agentic_bucket_policy(output).unwrap().status(),
            204
        );
    }
}
