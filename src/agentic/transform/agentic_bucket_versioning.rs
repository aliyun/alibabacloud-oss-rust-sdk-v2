//! Serde for the agentic bucket versioning operations.

use super::agentic_input;
use crate::agentic::models::{
    GetAgenticBucketVersioningRequest, GetAgenticBucketVersioningResult,
    PutAgenticBucketVersioningRequest, PutAgenticBucketVersioningResult,
};
use crate::models::VersioningConfiguration;
use crate::transform::{fill_common, merge_common, require_non_empty, take_buffered_body};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

/// The sub-resource that addresses the versioning state of an agentic bucket.
const VERSIONING: &str = "versioning";

pub(crate) fn from_put_agentic_bucket_versioning(
    request: &PutAgenticBucketVersioningRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is required.
    let configuration = match &request.versioning_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("versioning_configuration")),
    };
    let mut input = agentic_input(
        "PutAgenticBucketVersioning",
        http::Method::PUT,
        request.bucket.clone(),
        &[VERSIONING],
        "application/xml",
    );

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    let xml_body = quick_xml::se::to_string_with_root("VersioningConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_agentic_bucket_versioning(
    mut output: OperationOutput,
) -> Result<PutAgenticBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutAgenticBucketVersioningResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_agentic_bucket_versioning(
    request: &GetAgenticBucketVersioningRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = agentic_input(
        "GetAgenticBucketVersioning",
        http::Method::GET,
        request.bucket.clone(),
        &[VERSIONING],
        "application/xml",
    );

    // Common extension first (GetAgenticBucketVersioning has no typed properties).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_agentic_bucket_versioning(
    mut output: OperationOutput,
) -> Result<GetAgenticBucketVersioningResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetAgenticBucketVersioningResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.versioning_configuration = Some(quick_xml::de::from_str::<VersioningConfiguration>(
            &data_str,
        )?);
    }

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
    async fn from_put_agentic_bucket_versioning_serializes_the_status() {
        let request = PutAgenticBucketVersioningRequest {
            bucket: Some("my-agentic".to_string()),
            versioning_configuration: Some(VersioningConfiguration {
                status: Some("Enabled".to_string()),
            }),
            ..Default::default()
        };

        let input = from_put_agentic_bucket_versioning(&request).unwrap();
        assert_eq!(input.op_name, "PutAgenticBucketVersioning");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(
            input.parameters.get("versioning").map(String::as_str),
            Some("")
        );
        assert_eq!(sub_resources_of(&input), ["agenticBucket", "versioning"]);

        let expected_xml =
            "<VersioningConfiguration><Status>Enabled</Status></VersioningConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[test]
    fn from_put_agentic_bucket_versioning_requires_the_configuration() {
        let request = PutAgenticBucketVersioningRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let err = from_put_agentic_bucket_versioning(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("versioning_configuration"), "{err}");
    }

    #[test]
    fn from_get_agentic_bucket_versioning_maps_the_wire_shape() {
        let request = GetAgenticBucketVersioningRequest {
            bucket: Some("my-agentic".to_string()),
            ..Default::default()
        };

        let input = from_get_agentic_bucket_versioning(&request).unwrap();
        assert_eq!(input.op_name, "GetAgenticBucketVersioning");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(
            input.parameters.get("versioning").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn to_get_agentic_bucket_versioning_reads_the_status() {
        let result = to_get_agentic_bucket_versioning(output_of(
            "<VersioningConfiguration><Status>Suspended</Status></VersioningConfiguration>",
        ))
        .unwrap();

        assert_eq!(
            result
                .versioning_configuration
                .as_ref()
                .and_then(|configuration| configuration.status.as_ref())
                .map(String::as_str),
            Some("Suspended")
        );
    }

    #[test]
    fn to_get_agentic_bucket_versioning_empty_body() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_get_agentic_bucket_versioning(output).unwrap();
        assert!(result.versioning_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_put_agentic_bucket_versioning_keeps_the_response_only() {
        let output = OperationOutput {
            status: 200,
            headers: Headers::from_iter([("x-oss-request-id", "id-1234")]),
            ..Default::default()
        };

        let result = to_put_agentic_bucket_versioning(output).unwrap();
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }
}
