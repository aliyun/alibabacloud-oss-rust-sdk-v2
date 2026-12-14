//! Serde for bucket policy operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    DeleteBucketPolicyRequest, DeleteBucketPolicyResult, GetBucketPolicyRequest,
    GetBucketPolicyResult, GetBucketPolicyStatusRequest, GetBucketPolicyStatusResult, PolicyStatus,
    PutBucketPolicyRequest, PutBucketPolicyResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_policy(
    request: &PutBucketPolicyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The policy document is the whole point of the request, so it is required.
    let body = match &request.body {
        Some(v) => v,
        None => return Err(new_err_param_required("body")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketPolicy".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("policy", "")]),
        headers: Headers::from_iter([("Content-Type", "application/json")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The document is the body and is carried verbatim, so the only content
    // transformation is the digest; Content-MD5 is inserted last so it always wins.
    let md5 = calc_content_md5(body.as_bytes());
    input.body = Some(RequestBody::from_string(body.clone()));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_policy(
    mut output: OperationOutput,
) -> Result<PutBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketPolicyResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_policy(
    request: &GetBucketPolicyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketPolicy".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("policy", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_policy(
    mut output: OperationOutput,
) -> Result<GetBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketPolicyResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        // The policy is JSON, so the body is handed back verbatim rather than parsed:
        // the service keeps the document the caller wrote, including the parts the SDK
        // does not model.
        result.body = Some(String::from_utf8_lossy(&body_data).into_owned());
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_bucket_policy(
    request: &DeleteBucketPolicyRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteBucketPolicy".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        parameters: params([("policy", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket_policy(
    mut output: OperationOutput,
) -> Result<DeleteBucketPolicyResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketPolicyResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_policy_status(
    request: &GetBucketPolicyStatusRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketPolicyStatus".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        // The verdict lives on its own subresource, not on the policy itself.
        parameters: params([("policyStatus", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_policy_status(
    mut output: OperationOutput,
) -> Result<GetBucketPolicyStatusResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketPolicyStatusResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.policy_status = Some(quick_xml::de::from_str::<PolicyStatus>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[tokio::test]
    async fn from_put_bucket_policy_carries_the_document_and_md5() {
        let document = r#"{"Version":"1","Statement":[]}"#.to_string();
        let request = PutBucketPolicyRequest {
            bucket: Some("bucket".to_string()),
            body: Some(document.clone()),
            ..Default::default()
        };

        let input = from_put_bucket_policy(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketPolicy");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.parameters.get("policy").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-Type"), Some("application/json"));

        // The document is sent verbatim, whitespace and key order included.
        assert_eq!(drain_input_body(&input).await, document.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(document.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_policy_keeps_a_common_content_type_over_the_default() {
        let mut request = PutBucketPolicyRequest {
            bucket: Some("bucket".to_string()),
            body: Some("{}".to_string()),
            ..Default::default()
        };
        request.set_header("Content-Type", "application/json; charset=utf-8");

        let input = from_put_bucket_policy(&request).unwrap();
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/json; charset=utf-8")
        );
    }

    #[test]
    fn from_put_bucket_policy_requires_bucket_and_body() {
        let err = from_put_bucket_policy(&PutBucketPolicyRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketPolicyRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_policy(&request)
            .expect_err("the document is required")
            .to_string();
        assert!(err.contains("body"), "{err}");
    }

    #[test]
    fn from_get_bucket_policy_maps_the_subresource() {
        let request = GetBucketPolicyRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_policy(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketPolicy");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.parameters.get("policy").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_policy_requires_bucket() {
        let err = from_get_bucket_policy(&GetBucketPolicyRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_delete_bucket_policy_maps_the_subresource() {
        let request = DeleteBucketPolicyRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_bucket_policy(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucketPolicy");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.parameters.get("policy").map(String::as_str), Some(""));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_bucket_policy_requires_bucket() {
        let err = from_delete_bucket_policy(&DeleteBucketPolicyRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_get_bucket_policy_status_maps_its_own_subresource() {
        let request = GetBucketPolicyStatusRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_policy_status(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketPolicyStatus");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("policyStatus").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_policy_status_requires_bucket() {
        let err = from_get_bucket_policy_status(&GetBucketPolicyStatusRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_policy_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_policy(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_delete_bucket_policy_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_delete_bucket_policy(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_policy_returns_the_document_verbatim() {
        let output = output_with_body(
            "{\"Version\":\"1\",\"Statement\":[{\"Effect\":\"Deny\",\"Principal\":[\"*\"],\
             \"Resource\":[\"acs:oss:*:*:bucket\"]}]}",
        );

        let result = to_get_bucket_policy(output).unwrap();
        let body = result.body.as_ref().expect("a policy body");
        // Nothing is reordered or dropped on the way back, so the caller can compare
        // the document with what it wrote.
        assert!(body.starts_with("{\"Version\":\"1\""), "{body}");
        assert!(body.contains("\"Effect\":\"Deny\""), "{body}");
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_policy_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_policy(output).unwrap();
        assert!(result.body.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_policy_status_parses_the_flag() {
        let output = output_with_body("<PolicyStatus><IsPublic>false</IsPublic></PolicyStatus>");

        let result = to_get_bucket_policy_status(output).unwrap();
        assert_eq!(
            result
                .policy_status
                .as_ref()
                .expect("a status body")
                .is_public,
            Some(false)
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_policy_status_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the element.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PolicyStatus>\n  \
             <IsPublic>true</IsPublic>\n</PolicyStatus>\n",
        );

        let result = to_get_bucket_policy_status(output).unwrap();
        assert_eq!(
            result
                .policy_status
                .as_ref()
                .expect("a status body")
                .is_public,
            Some(true)
        );
    }

    #[test]
    fn to_get_bucket_policy_status_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_policy_status(output).unwrap();
        assert!(result.policy_status.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_policy_status_rejects_malformed_xml() {
        let output = output_with_body("<PolicyStatus>");

        let err = to_get_bucket_policy_status(output).expect_err("the body is malformed");
        assert!(err.to_string().contains("PolicyStatus"), "{err}");
    }
}
