//! Serde for bucket resource group operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    BucketResourceGroupConfiguration, GetBucketResourceGroupRequest, GetBucketResourceGroupResult,
    PutBucketResourceGroupRequest, PutBucketResourceGroupResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_resource_group(
    request: &PutBucketResourceGroupRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The resource group is the whole point of the request, so it is required.
    let configuration = match &request.bucket_resource_group_configuration {
        Some(v) => v,
        None => {
            return Err(new_err_param_required(
                "bucket_resource_group_configuration",
            ));
        }
    };
    let mut input = OperationInput {
        op_name: "PutBucketResourceGroup".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("resourceGroup", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it; inserted
    // last so it always wins.
    let xml_body =
        quick_xml::se::to_string_with_root("BucketResourceGroupConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_resource_group(
    mut output: OperationOutput,
) -> Result<PutBucketResourceGroupResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketResourceGroupResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_resource_group(
    request: &GetBucketResourceGroupRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketResourceGroup".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("resourceGroup", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_resource_group(
    mut output: OperationOutput,
) -> Result<GetBucketResourceGroupResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketResourceGroupResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.bucket_resource_group_configuration = Some(quick_xml::de::from_str::<
            BucketResourceGroupConfiguration,
        >(&data_str)?);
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

    fn configuration(id: Option<&str>) -> BucketResourceGroupConfiguration {
        BucketResourceGroupConfiguration {
            resource_group_id: id.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn from_put_bucket_resource_group_serializes_xml_and_md5() {
        let request = PutBucketResourceGroupRequest {
            bucket: Some("bucket".to_string()),
            bucket_resource_group_configuration: Some(configuration(Some("rg-aekz****"))),
            ..Default::default()
        };

        let input = from_put_bucket_resource_group(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketResourceGroup");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("resourceGroup").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<BucketResourceGroupConfiguration>\
                            <ResourceGroupId>rg-aekz****</ResourceGroupId>\
                            </BucketResourceGroupConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_resource_group_carries_an_empty_configuration() {
        let request = PutBucketResourceGroupRequest {
            bucket: Some("bucket".to_string()),
            bucket_resource_group_configuration: Some(BucketResourceGroupConfiguration::default()),
            ..Default::default()
        };

        let input = from_put_bucket_resource_group(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the rejection of a
        // configuration without an id to the service.
        assert_eq!(
            drain_input_body(&input).await,
            b"<BucketResourceGroupConfiguration/>".as_slice()
        );
    }

    #[test]
    fn from_put_bucket_resource_group_requires_bucket_and_configuration() {
        let err = from_put_bucket_resource_group(&PutBucketResourceGroupRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketResourceGroupRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_resource_group(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("bucket_resource_group_configuration"), "{err}");
    }

    #[test]
    fn from_get_bucket_resource_group_maps_the_subresource() {
        let request = GetBucketResourceGroupRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_resource_group(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketResourceGroup");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("resourceGroup").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_bucket_resource_group_merges_the_common_extension() {
        let mut request = GetBucketResourceGroupRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        request.set_parameter("resourceGroup", "override");

        let input = from_get_bucket_resource_group(&request).unwrap();
        // The bag lands after the literal defaults, so a common entry replaces the
        // subresource the operation writes on its own.
        assert_eq!(
            input.parameters.get("resourceGroup").map(String::as_str),
            Some("override")
        );
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );

        let mut request = PutBucketResourceGroupRequest {
            bucket: Some("bucket".to_string()),
            bucket_resource_group_configuration: Some(configuration(Some("rg-1"))),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        let input = from_put_bucket_resource_group(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );
        assert_eq!(
            input.parameters.get("resourceGroup").map(String::as_str),
            Some("")
        );
    }

    #[test]
    fn from_get_bucket_resource_group_requires_bucket() {
        let err = from_get_bucket_resource_group(&GetBucketResourceGroupRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_resource_group_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_resource_group(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_resource_group_parses_the_id() {
        let output = output_with_body(
            "<BucketResourceGroupConfiguration><ResourceGroupId>rg-aekz****\
             </ResourceGroupId></BucketResourceGroupConfiguration>",
        );

        let result = to_get_bucket_resource_group(output).unwrap();
        assert_eq!(
            result
                .bucket_resource_group_configuration
                .as_ref()
                .expect("a configuration body")
                .resource_group_id
                .as_deref(),
            Some("rg-aekz****")
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_resource_group_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the element.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<\
             BucketResourceGroupConfiguration>\n  <ResourceGroupId>rg-1</ResourceGroupId>\n\
             </BucketResourceGroupConfiguration>\n",
        );

        let result = to_get_bucket_resource_group(output).unwrap();
        assert_eq!(
            result
                .bucket_resource_group_configuration
                .as_ref()
                .expect("a configuration body")
                .resource_group_id
                .as_deref(),
            Some("rg-1")
        );
    }

    #[test]
    fn to_get_bucket_resource_group_reads_a_missing_id_as_none() {
        let output = output_with_body("<BucketResourceGroupConfiguration />");

        let result = to_get_bucket_resource_group(output).unwrap();
        assert_eq!(
            result
                .bucket_resource_group_configuration
                .as_ref()
                .expect("a configuration body")
                .resource_group_id,
            None
        );
    }

    #[test]
    fn to_get_bucket_resource_group_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_resource_group(output).unwrap();
        assert!(result.bucket_resource_group_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_resource_group_rejects_malformed_xml() {
        let output = output_with_body("<BucketResourceGroupConfiguration>");

        let err = to_get_bucket_resource_group(output).expect_err("the body is malformed");
        assert!(err.to_string().contains("ill-formed"), "{err}");
    }
}
