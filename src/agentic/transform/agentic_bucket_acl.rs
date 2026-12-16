//! Serde for the agentic bucket ACL operations.

use super::agentic_input;
use crate::agentic::models::{
    GetAgenticBucketAclRequest, GetAgenticBucketAclResult, PutAgenticBucketAclRequest,
    PutAgenticBucketAclResult,
};
use crate::models::AccessControlPolicy;
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::EMPTY_CONTENT_MD5;
use crate::{OperationInput, OperationOutput};

pub(crate) fn from_put_agentic_bucket_acl(
    request: &PutAgenticBucketAclRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The ACL is required.
    require_non_empty("acl", &request.acl)?;
    let mut input = agentic_input(
        "PutAgenticBucketAcl",
        http::Method::PUT,
        request.bucket.clone(),
        &["acl"],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    if let Some(acl) = &request.acl {
        input.headers.insert("x-oss-acl", acl);
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_acl(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketAclResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket_acl(
    request: &GetAgenticBucketAclRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucketAcl",
        http::Method::GET,
        request.bucket.clone(),
        &["acl"],
        "application/xml",
    );

    // Common extension first (GetAgenticBucketAcl has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket_acl(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketAclResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketAclResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.access_control_policy =
            Some(quick_xml::de::from_str::<AccessControlPolicy>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Headers, ResponseBody};
    use bytes::Bytes;

    #[test]
    fn from_put_agentic_bucket_acl_requires_bucket_and_acl() {
        let err = from_put_agentic_bucket_acl(&PutAgenticBucketAclRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutAgenticBucketAclRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };
        let err = from_put_agentic_bucket_acl(&request)
            .expect_err("the acl is required")
            .to_string();
        assert!(err.contains("acl"), "{err}");
    }

    #[test]
    fn from_put_agentic_bucket_acl_carries_the_acl_header() {
        let request = PutAgenticBucketAclRequest {
            bucket: Some("my-agentic".to_string()),
            acl: Some("private".to_string()),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_acl(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketAcl");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.headers.get("x-oss-acl"), Some("private"));
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
        assert_eq!(
            input.parameters.get("agenticBucket").map(String::as_str),
            Some("")
        );
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_agentic_bucket_acl_maps_the_wire_shape() {
        let request = GetAgenticBucketAclRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket_acl(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucketAcl");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
    }

    #[test]
    fn to_get_agentic_bucket_acl_reads_the_policy() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: ResponseBody::Buffered(Bytes::from(
                "<AccessControlPolicy><Owner><ID>123</ID><DisplayName>me</DisplayName></Owner>\
                 <AccessControlList><Grant>private</Grant></AccessControlList>\
                 </AccessControlPolicy>",
            )),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_acl(output).unwrap();
        assert_eq!(result.acl(), "private");
        assert_eq!(
            result
                .access_control_policy
                .as_ref()
                .and_then(|policy| policy.owner.as_ref())
                .and_then(|owner| owner.id.as_ref())
                .map(String::as_str),
            Some("123")
        );
    }

    #[test]
    fn to_get_agentic_bucket_acl_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_acl(output).unwrap();
        assert!(result.access_control_policy.is_none());
        assert_eq!(result.acl(), "");
    }

    #[test]
    fn to_put_agentic_bucket_acl_keeps_the_response_only() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_put_agentic_bucket_acl(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }
}
