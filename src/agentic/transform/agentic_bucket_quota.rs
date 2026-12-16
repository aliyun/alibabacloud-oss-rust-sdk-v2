//! Serde for the agentic bucket storage quota operations.

use super::agentic_input;
use crate::agentic::models::{
    DeleteAgenticBucketStorageQuotaRequest, DeleteAgenticBucketStorageQuotaResult,
    GetAgenticBucketStorageQuotaRequest, GetAgenticBucketStorageQuotaResult,
    PutAgenticBucketStorageQuotaRequest, PutAgenticBucketStorageQuotaResult, QuotaConfiguration,
};
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

/// The sub-resource that addresses the storage quota of an agentic bucket.
const QUOTA: &str = "quota";

pub(crate) fn from_put_agentic_bucket_storage_quota(
    request: &PutAgenticBucketStorageQuotaRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is required.
    let configuration = match &request.quota_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("quota_configuration")),
    };
    let mut input = agentic_input(
        "PutAgenticBucketStorageQuota",
        http::Method::PUT,
        request.bucket.clone(),
        &[QUOTA],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    let xml_body = quick_xml::se::to_string_with_root("QuotaConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_storage_quota(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketStorageQuotaResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketStorageQuotaResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket_storage_quota(
    request: &GetAgenticBucketStorageQuotaRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucketStorageQuota",
        http::Method::GET,
        request.bucket.clone(),
        &[QUOTA],
        "application/xml",
    );

    // Common extension first (GetAgenticBucketStorageQuota has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket_storage_quota(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketStorageQuotaResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketStorageQuotaResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.quota_configuration =
            Some(quick_xml::de::from_str::<QuotaConfiguration>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_agentic_bucket_storage_quota(
    request: &DeleteAgenticBucketStorageQuotaRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "DeleteAgenticBucketStorageQuota",
        http::Method::DELETE,
        request.bucket.clone(),
        &[QUOTA],
        "application/xml",
    );

    // Common extension first (DeleteAgenticBucketStorageQuota has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_agentic_bucket_storage_quota(
    mut output: OperationOutput,
) -> Result<DeleteAgenticBucketStorageQuotaResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteAgenticBucketStorageQuotaResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Headers, ResponseBody};
    use bytes::Bytes;
    use futures_util::StreamExt;

    fn output_of(body: &'static str) -> OperationOutput {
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

    #[tokio::test]
    async fn from_put_agentic_bucket_storage_quota_serializes_the_configuration() {
        let request = PutAgenticBucketStorageQuotaRequest {
            bucket: Some("my-agentic".to_string()),
            quota_configuration: Some(QuotaConfiguration {
                storage_quota: Some(1024),
                mode: Some("warning".to_string()),
                current_usage: None,
            }),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_storage_quota(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketStorageQuota");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.parameters.get("quota").map(String::as_str), Some(""));
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "quota"]);

        // The body carries the written quota; the usage is reported by the service.
        let expected_xml = "<QuotaConfiguration><StorageQuota>1024</StorageQuota><Mode>warning</Mode>\
             </QuotaConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_agentic_bucket_storage_quota_requires_the_configuration() {
        let request = PutAgenticBucketStorageQuotaRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let err = from_put_agentic_bucket_storage_quota(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("quota_configuration"), "{err}");
    }

    #[test]
    fn from_get_agentic_bucket_storage_quota_maps_the_wire_shape() {
        let request = GetAgenticBucketStorageQuotaRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket_storage_quota(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucketStorageQuota");
        assert_eq!(input.parameters.get("quota").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_agentic_bucket_storage_quota_maps_the_wire_shape() {
        let request = DeleteAgenticBucketStorageQuotaRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_delete_agentic_bucket_storage_quota(&request).unwrap();
        assert_eq!(input.op_name, "DeleteAgenticBucketStorageQuota");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "quota"]);
    }

    #[test]
    fn to_get_agentic_bucket_storage_quota_reads_the_usage() {
        let result = to_get_agentic_bucket_storage_quota(output_of(
            "<QuotaConfiguration><StorageQuota>1024</StorageQuota><Mode>warning</Mode>\
             <CurrentUsage>512</CurrentUsage></QuotaConfiguration>",
        ))
        .unwrap();

        let configuration = result.quota_configuration.expect("a quota body");
        assert_eq!(configuration.storage_quota, Some(1024));
        assert_eq!(configuration.mode.as_deref(), Some("warning"));
        assert_eq!(configuration.current_usage, Some(512));
    }

    #[test]
    fn to_get_agentic_bucket_storage_quota_empty_body() {
        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_storage_quota(output).unwrap();
        assert!(result.quota_configuration.is_none());
        assert_eq!(result.status(), 204);
    }

    #[test]
    fn to_write_results_keep_the_response_only() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(
            to_put_agentic_bucket_storage_quota(output)
                .unwrap()
                .status(),
            200
        );

        let output = OperationOutput {
            status: 204,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };
        assert_eq!(
            to_delete_agentic_bucket_storage_quota(output)
                .unwrap()
                .status(),
            204
        );
    }
}
