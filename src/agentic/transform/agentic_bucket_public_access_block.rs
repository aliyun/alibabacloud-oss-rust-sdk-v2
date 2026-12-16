//! Serde for the agentic bucket Block Public Access operations.

use super::agentic_input;
use crate::agentic::models::{
    DeleteAgenticBucketPublicAccessBlockRequest, DeleteAgenticBucketPublicAccessBlockResult,
    GetAgenticBucketPublicAccessBlockRequest, GetAgenticBucketPublicAccessBlockResult,
    PutAgenticBucketPublicAccessBlockRequest, PutAgenticBucketPublicAccessBlockResult,
};
use crate::models::PublicAccessBlockConfiguration;
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

/// The sub-resource that addresses the Block Public Access setting of an agentic bucket.
const PUBLIC_ACCESS_BLOCK: &str = "publicAccessBlock";

pub(crate) fn from_put_agentic_bucket_public_access_block(
    request: &PutAgenticBucketPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is required.
    let configuration = match &request.public_access_block_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("public_access_block_configuration")),
    };
    let mut input = agentic_input(
        "PutAgenticBucketPublicAccessBlock",
        http::Method::PUT,
        request.bucket.clone(),
        &[PUBLIC_ACCESS_BLOCK],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    let xml_body =
        quick_xml::se::to_string_with_root("PublicAccessBlockConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_public_access_block(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketPublicAccessBlockResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket_public_access_block(
    request: &GetAgenticBucketPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucketPublicAccessBlock",
        http::Method::GET,
        request.bucket.clone(),
        &[PUBLIC_ACCESS_BLOCK],
        "application/xml",
    );

    // Common extension first (GetAgenticBucketPublicAccessBlock has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket_public_access_block(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketPublicAccessBlockResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.public_access_block_configuration = Some(quick_xml::de::from_str::<
            PublicAccessBlockConfiguration,
        >(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_agentic_bucket_public_access_block(
    request: &DeleteAgenticBucketPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "DeleteAgenticBucketPublicAccessBlock",
        http::Method::DELETE,
        request.bucket.clone(),
        &[PUBLIC_ACCESS_BLOCK],
        "application/xml",
    );

    // Common extension first (DeleteAgenticBucketPublicAccessBlock has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_agentic_bucket_public_access_block(
    mut output: OperationOutput,
) -> Result<DeleteAgenticBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteAgenticBucketPublicAccessBlockResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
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
    async fn from_put_agentic_bucket_public_access_block_serializes_the_flag() {
        let request = PutAgenticBucketPublicAccessBlockRequest {
            bucket: Some("my-agentic".to_string()),
            public_access_block_configuration: Some(PublicAccessBlockConfiguration {
                block_public_access: Some(true),
            }),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketPublicAccessBlock");
        assert_eq!(
            input
                .parameters
                .get("publicAccessBlock")
                .map(String::as_str),
            Some("")
        );
        assert_eq!(
            sub_resources_of(&input),
            ["agenticBucket", "publicAccessBlock"]
        );

        let expected_xml = "<PublicAccessBlockConfiguration><BlockPublicAccess>true\
             </BlockPublicAccess></PublicAccessBlockConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_agentic_bucket_public_access_block_requires_the_configuration() {
        let request = PutAgenticBucketPublicAccessBlockRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let err = from_put_agentic_bucket_public_access_block(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("public_access_block_configuration"), "{err}");
    }

    #[test]
    fn from_get_agentic_bucket_public_access_block_maps_the_wire_shape() {
        let request = GetAgenticBucketPublicAccessBlockRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucketPublicAccessBlock");
        assert_eq!(input.method, http::Method::GET);
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_agentic_bucket_public_access_block_maps_the_wire_shape() {
        let request = DeleteAgenticBucketPublicAccessBlockRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_delete_agentic_bucket_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "DeleteAgenticBucketPublicAccessBlock");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(
            input
                .parameters
                .get("publicAccessBlock")
                .map(String::as_str),
            Some("")
        );
    }

    #[test]
    fn to_get_agentic_bucket_public_access_block_reads_the_flag() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: ResponseBody::Buffered(Bytes::from(
                "<PublicAccessBlockConfiguration><BlockPublicAccess>false\
                 </BlockPublicAccess></PublicAccessBlockConfiguration>",
            )),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_public_access_block(output).unwrap();
        assert_eq!(
            result
                .public_access_block_configuration
                .as_ref()
                .and_then(|configuration| configuration.block_public_access),
            Some(false)
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_agentic_bucket_public_access_block_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_public_access_block(output).unwrap();
        assert!(result.public_access_block_configuration.is_none());
    }

    #[test]
    fn to_write_results_keep_the_response_only() {
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(
            to_put_agentic_bucket_public_access_block(output)
                .unwrap()
                .status(),
            204
        );

        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(
            to_delete_agentic_bucket_public_access_block(output)
                .unwrap()
                .status(),
            204
        );
    }
}
