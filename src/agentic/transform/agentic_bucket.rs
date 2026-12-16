//! Serde for the agentic bucket operations: create, delete, query and list an agentic
//! bucket, and configure its status.

use super::agentic_input;
use crate::agentic::models::{
    AgenticBucketInfo, CreateAgenticBucketRequest, CreateAgenticBucketResult,
    DeleteAgenticBucketRequest, DeleteAgenticBucketResult, GetAgenticBucketRequest,
    GetAgenticBucketResult, ListAgenticBucketsRequest, ListAgenticBucketsResult,
    ListAgenticBucketsResultXml, PutAgenticBucketStatusRequest, PutAgenticBucketStatusResult,
};
use crate::models::ToWire;
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_create_agentic_bucket(
    request: &CreateAgenticBucketRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "CreateAgenticBucket",
        http::Method::PUT,
        request.bucket.clone(),
        &[],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is an optional body; without one the bucket is created with
    // the defaults.
    match &request.create_agentic_bucket_configuration {
        Some(configuration) => {
            let xml_body = quick_xml::se::to_string_with_root(
                "CreateAgenticBucketConfiguration",
                configuration,
            )?;
            let md5 = calc_content_md5(xml_body.as_bytes());
            input.body = Some(RequestBody::from_string(xml_body));
            input.headers.insert("Content-MD5", md5);
        }
        None => {
            input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);
        }
    }

    Ok(input)
}

pub(crate) fn to_create_agentic_bucket(
    mut output: OperationOutput,
) -> Result<CreateAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = CreateAgenticBucketResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_delete_agentic_bucket(
    request: &DeleteAgenticBucketRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "DeleteAgenticBucket",
        http::Method::DELETE,
        request.bucket.clone(),
        &[],
        // The operation has no body and no XML content description.
        "application/octet-stream",
    );

    // Common extension first (DeleteAgenticBucket has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_agentic_bucket(
    mut output: OperationOutput,
) -> Result<DeleteAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteAgenticBucketResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket(
    request: &GetAgenticBucketRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucket",
        http::Method::GET,
        request.bucket.clone(),
        &[],
        "application/xml",
    );

    // Common extension first (GetAgenticBucket has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.agentic_bucket_info = Some(quick_xml::de::from_str::<AgenticBucketInfo>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_put_agentic_bucket_status(
    request: &PutAgenticBucketStatusRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The status is required.
    let status = match &request.agentic_bucket_status {
        Some(v) => v,
        None => return Err(new_err_param_required("agentic_bucket_status")),
    };
    let mut input = agentic_input(
        "PutAgenticBucketStatus",
        http::Method::PUT,
        request.bucket.clone(),
        &["status"],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    let xml_body = quick_xml::se::to_string_with_root("AgenticBucketStatus", status)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_status(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketStatusResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketStatusResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_list_agentic_buckets(
    request: &ListAgenticBucketsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    // The listing is region-level: the input carries no bucket, and the endpoint host
    // addresses the service.
    let mut input = agentic_input(
        "ListAgenticBuckets",
        http::Method::GET,
        None,
        &[],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    if let Some(v) = &request.continuation_token {
        input
            .parameters
            .insert("continuation-token".to_string(), v.to_wire());
    }
    if let Some(v) = &request.max_keys {
        input.parameters.insert("max-keys".to_string(), v.to_wire());
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_list_agentic_buckets(
    mut output: OperationOutput,
) -> Result<ListAgenticBucketsResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = ListAgenticBucketsResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        let xml = quick_xml::de::from_str::<ListAgenticBucketsResultXml>(&data_str)?;
        result.region = xml.region;
        result.owner = xml.owner;
        result.continuation_token = xml.continuation_token;
        result.next_continuation_token = xml.next_continuation_token;
        result.is_truncated = xml.is_truncated;
        result.agentic_buckets = xml.agentic_buckets;
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agentic::models::{AgenticBucketStatus, CreateAgenticBucketConfiguration};
    use crate::{Headers, ResponseBody};
    use bytes::Bytes;
    use futures_util::StreamExt;

    fn body_of(body: &'static str) -> OperationOutput {
        OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            body: ResponseBody::Buffered(Bytes::from(body)),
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

    fn sub_resources_of(input: &OperationInput) -> Vec<String> {
        input
            .op_metadata
            .get("SubResource")
            .and_then(|value| value.downcast_ref::<Vec<String>>())
            .cloned()
            .unwrap_or_default()
    }

    #[test]
    fn from_create_agentic_bucket_addresses_the_agentic_subresource() {
        let request = CreateAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_create_agentic_bucket(&request).unwrap();
        assert_eq!(input.op_name, "CreateAgenticBucket");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("my-agentic"));
        assert_eq!(
            input.parameters.get("agenticBucket").map(String::as_str),
            Some("")
        );
        assert_eq!(input.parameters.len(), 1);
        assert_eq!(sub_resources_of(&input), ["agenticBucket"]);
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[tokio::test]
    async fn from_create_agentic_bucket_serializes_the_configuration() {
        let request = CreateAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            create_agentic_bucket_configuration: Some(CreateAgenticBucketConfiguration {
                storage_class: Some("IA".to_string()),
                data_redundancy_type: Some("ZRS".to_string()),
            }),
            ..Default::default()
        };

        let input = from_create_agentic_bucket(&request).unwrap();
        let expected_xml = "<CreateAgenticBucketConfiguration><StorageClass>IA</StorageClass>\
             <DataRedundancyType>ZRS</DataRedundancyType></CreateAgenticBucketConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_create_agentic_bucket_requires_bucket() {
        let err = from_create_agentic_bucket(&CreateAgenticBucketRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_delete_agentic_bucket_maps_the_wire_shape() {
        let request = DeleteAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_delete_agentic_bucket(&request).unwrap();
        assert_eq!(input.op_name, "DeleteAgenticBucket");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(
            input.headers.get("Content-Type"),
            Some("application/octet-stream")
        );
        assert_eq!(
            input.parameters.get("agenticBucket").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_agentic_bucket_maps_the_wire_shape() {
        let request = GetAgenticBucketRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucket");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(sub_resources_of(&input), ["agenticBucket"]);
    }

    #[test]
    fn from_put_agentic_bucket_status_requires_the_status() {
        let request = PutAgenticBucketStatusRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let err = from_put_agentic_bucket_status(&request)
            .expect_err("the status is required")
            .to_string();
        assert!(err.contains("agentic_bucket_status"), "{err}");
    }

    #[tokio::test]
    async fn from_put_agentic_bucket_status_adds_the_status_subresource() {
        let request = PutAgenticBucketStatusRequest {
            bucket: Some("my-agentic".to_string()),
            agentic_bucket_status: Some(AgenticBucketStatus {
                status: Some("enabled".to_string()),
            }),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_status(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketStatus");
        assert_eq!(input.parameters.get("status").map(String::as_str), Some(""));
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "status"]);
        assert_eq!(
            drain_input_body(&input).await,
            b"<AgenticBucketStatus><Status>enabled</Status></AgenticBucketStatus>"
        );
    }

    #[test]
    fn from_list_agentic_buckets_addresses_no_bucket() {
        let request = ListAgenticBucketsRequest {
            continuation_token: Some("token-1".to_string()),
            max_keys: Some(50),
            ..Default::default()
        };

        let input = from_list_agentic_buckets(&request).unwrap();
        assert_eq!(input.op_name, "ListAgenticBuckets");
        assert_eq!(input.method, http::Method::GET);
        assert!(input.bucket.is_none());
        assert_eq!(
            input
                .parameters
                .get("continuation-token")
                .map(String::as_str),
            Some("token-1")
        );
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("50")
        );
        assert_eq!(sub_resources_of(&input), ["agenticBucket"]);
    }

    #[test]
    fn from_list_agentic_buckets_keeps_the_common_overrides() {
        let mut request = ListAgenticBucketsRequest::default();
        request.set_parameter("max-keys", "200");
        request.set_header("x-oss-test", "value");

        let input = from_list_agentic_buckets(&request).unwrap();
        assert_eq!(
            input.parameters.get("max-keys").map(String::as_str),
            Some("200")
        );
        assert_eq!(input.headers.get("x-oss-test"), Some("value"));
    }

    #[test]
    fn to_get_agentic_bucket_reads_the_info() {
        let output = body_of(
            "<AgenticBucketInfo><Name>my-agentic-123-cn-hangzhou-ab-apsr</Name>\
             <Owner>123</Owner><Region>cn-hangzhou</Region><StorageClass>Standard</StorageClass>\
             <Status>enabled</Status><CreateTime>2026-01-01T00:00:00.000Z</CreateTime>\
             <ACL>private</ACL><Versioning>Suspended</Versioning>\
             <ServerSideEncryptionRule><ApplyServerSideEncryptionByDefault>\
             <SSEAlgorithm>AES256</SSEAlgorithm></ApplyServerSideEncryptionByDefault>\
             </ServerSideEncryptionRule></AgenticBucketInfo>",
        );

        let result = to_get_agentic_bucket(output).unwrap();
        let info = result.agentic_bucket_info.as_ref().expect("an info body");
        assert_eq!(
            info.name.as_deref(),
            Some("my-agentic-123-cn-hangzhou-ab-apsr")
        );
        assert_eq!(info.owner.as_deref(), Some("123"));
        assert_eq!(info.status.as_deref(), Some("enabled"));
        assert_eq!(info.acl.as_deref(), Some("private"));
        assert_eq!(
            info.server_side_encryption_rule
                .as_ref()
                .and_then(|rule| rule.apply_server_side_encryption_by_default.as_ref())
                .and_then(|by_default| by_default.sse_algorithm.as_ref())
                .map(String::as_str),
            Some("AES256")
        );
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_list_agentic_buckets_reads_the_listing() {
        let output = body_of(
            "<ListAgenticBucketsResult><Region>cn-hangzhou</Region><Owner>123</Owner>\
             <IsTruncated>true</IsTruncated><NextContinuationToken>token-2</NextContinuationToken>\
             <AgenticBuckets><AgenticBucket><Name>a</Name><StorageClass>IA</StorageClass>\
             </AgenticBucket><AgenticBucket><Name>b</Name></AgenticBucket></AgenticBuckets>\
             </ListAgenticBucketsResult>",
        );

        let result = to_list_agentic_buckets(output).unwrap();
        assert_eq!(result.region(), "cn-hangzhou");
        assert_eq!(result.owner(), "123");
        assert!(result.is_truncated());
        assert_eq!(result.next_continuation_token(), "token-2");
        assert_eq!(result.agentic_buckets().len(), 2);
        assert_eq!(
            result.agentic_buckets()[0].storage_class.as_deref(),
            Some("IA")
        );
        assert_eq!(result.agentic_buckets()[1].name.as_deref(), Some("b"));
    }

    #[test]
    fn to_list_agentic_buckets_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_list_agentic_buckets(output).unwrap();
        assert!(result.agentic_buckets().is_empty());
        assert!(!result.is_truncated());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_empty_results_keep_the_response_only() {
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        assert_eq!(to_create_agentic_bucket(output).unwrap().status(), 204);
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(to_delete_agentic_bucket(output).unwrap().status(), 204);
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(to_put_agentic_bucket_status(output).unwrap().status(), 200);
    }
}
