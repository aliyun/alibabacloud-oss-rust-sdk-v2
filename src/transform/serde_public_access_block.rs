//! Serde for public access block operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    DeleteBucketPublicAccessBlockRequest, DeleteBucketPublicAccessBlockResult,
    DeletePublicAccessBlockRequest, DeletePublicAccessBlockResult,
    GetBucketPublicAccessBlockRequest, GetBucketPublicAccessBlockResult,
    GetPublicAccessBlockRequest, GetPublicAccessBlockResult, PublicAccessBlockConfiguration,
    PutBucketPublicAccessBlockRequest, PutBucketPublicAccessBlockResult,
    PutPublicAccessBlockRequest, PutPublicAccessBlockResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

/// The account-level operations name the account through the endpoint host, so the input carries
/// no bucket; only the subresource tells the service which setting to touch.
fn account_input(op_name: &str, method: http::Method) -> OperationInput {
    OperationInput {
        op_name: op_name.to_string(),
        method,
        parameters: params([("publicAccessBlock", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    }
}

fn bucket_input(
    op_name: &str,
    method: http::Method,
    bucket: &Option<String>,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", bucket)?;
    Ok(OperationInput {
        op_name: op_name.to_string(),
        method,
        bucket: bucket.clone(),
        parameters: params([("publicAccessBlock", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    })
}

/// Writes the configuration as the XML body and derives Content-MD5 from it. The digest is
/// inserted after the common bag so it always describes the bytes that go out.
fn with_configuration_body(
    input: &mut OperationInput,
    configuration: &PublicAccessBlockConfiguration,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let xml_body =
        quick_xml::se::to_string_with_root("PublicAccessBlockConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);
    Ok(())
}

fn configuration_of(
    request: &Option<PublicAccessBlockConfiguration>,
) -> Result<&PublicAccessBlockConfiguration, Box<dyn std::error::Error + Send + Sync>> {
    // The setting is the whole point of the request, so it is required.
    match request {
        Some(v) => Ok(v),
        None => Err(new_err_param_required("public_access_block_configuration")),
    }
}

pub(crate) fn from_put_public_access_block(
    request: &PutPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let configuration = configuration_of(&request.public_access_block_configuration)?;
    let mut input = account_input("PutPublicAccessBlock", http::Method::PUT);

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    with_configuration_body(&mut input, configuration)?;

    Ok(input)
}

pub(crate) fn to_put_public_access_block(
    mut output: OperationOutput,
) -> Result<PutPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutPublicAccessBlockResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_public_access_block(
    request: &GetPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let mut input = account_input("GetPublicAccessBlock", http::Method::GET);

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_public_access_block(
    mut output: OperationOutput,
) -> Result<GetPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetPublicAccessBlockResult::default();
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

pub(crate) fn from_delete_public_access_block(
    request: &DeletePublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let mut input = account_input("DeletePublicAccessBlock", http::Method::DELETE);

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_public_access_block(
    mut output: OperationOutput,
) -> Result<DeletePublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeletePublicAccessBlockResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_put_bucket_public_access_block(
    request: &PutBucketPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    // The bucket is checked before the body, the way the request layer of the family does.
    let mut input = bucket_input(
        "PutBucketPublicAccessBlock",
        http::Method::PUT,
        &request.bucket,
    )?;
    let configuration = configuration_of(&request.public_access_block_configuration)?;

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    with_configuration_body(&mut input, configuration)?;

    Ok(input)
}

pub(crate) fn to_put_bucket_public_access_block(
    mut output: OperationOutput,
) -> Result<PutBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketPublicAccessBlockResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_public_access_block(
    request: &GetBucketPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let mut input = bucket_input(
        "GetBucketPublicAccessBlock",
        http::Method::GET,
        &request.bucket,
    )?;

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_public_access_block(
    mut output: OperationOutput,
) -> Result<GetBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketPublicAccessBlockResult::default();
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

pub(crate) fn from_delete_bucket_public_access_block(
    request: &DeleteBucketPublicAccessBlockRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    let mut input = bucket_input(
        "DeleteBucketPublicAccessBlock",
        http::Method::DELETE,
        &request.bucket,
    )?;

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket_public_access_block(
    mut output: OperationOutput,
) -> Result<DeleteBucketPublicAccessBlockResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketPublicAccessBlockResult::default();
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

    fn configuration(block: Option<bool>) -> PublicAccessBlockConfiguration {
        PublicAccessBlockConfiguration {
            block_public_access: block,
        }
    }

    /// Every operation of the family writes the same subresource, whether or not it names a
    /// bucket.
    fn assert_subresource(input: &OperationInput) {
        assert_eq!(
            input
                .parameters
                .get("publicAccessBlock")
                .map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none());
    }

    #[tokio::test]
    async fn from_put_public_access_block_serializes_xml_and_md5() {
        let request = PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        };

        let input = from_put_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "PutPublicAccessBlock");
        assert_eq!(input.method, http::Method::PUT);
        // The account-level operation leaves the bucket out, so the request goes to the endpoint
        // host.
        assert_eq!(input.bucket, None);
        assert_eq!(
            input
                .parameters
                .get("publicAccessBlock")
                .map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<PublicAccessBlockConfiguration>\
                            <BlockPublicAccess>true</BlockPublicAccess>\
                            </PublicAccessBlockConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_public_access_block_writes_the_disabled_state() {
        // Turning the setting back off is a write of false, since the Delete resets the bucket to
        // following the account rather than to off.
        let request = PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(configuration(Some(false))),
            ..Default::default()
        };

        let input = from_put_public_access_block(&request).unwrap();
        assert_eq!(
            drain_input_body(&input).await,
            b"<PublicAccessBlockConfiguration><BlockPublicAccess>false</BlockPublicAccess>\
             </PublicAccessBlockConfiguration>"[..]
        );
    }

    #[tokio::test]
    async fn from_put_public_access_block_carries_an_empty_configuration() {
        let request = PutPublicAccessBlockRequest {
            public_access_block_configuration: Some(PublicAccessBlockConfiguration::default()),
            ..Default::default()
        };

        let input = from_put_public_access_block(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the judgement of a container without
        // the element to the service.
        assert_eq!(
            drain_input_body(&input).await,
            b"<PublicAccessBlockConfiguration/>".as_slice()
        );
    }

    #[test]
    fn from_put_public_access_block_requires_the_configuration() {
        // No bucket is addressed, so the configuration is the only required member.
        let err = from_put_public_access_block(&PutPublicAccessBlockRequest::default())
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("public_access_block_configuration"), "{err}");
    }

    #[test]
    fn from_get_public_access_block_maps_the_subresource() {
        let input = from_get_public_access_block(&GetPublicAccessBlockRequest::default()).unwrap();
        assert_eq!(input.op_name, "GetPublicAccessBlock");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket, None);
        assert_subresource(&input);
    }

    #[test]
    fn from_delete_public_access_block_maps_the_subresource() {
        let input =
            from_delete_public_access_block(&DeletePublicAccessBlockRequest::default()).unwrap();
        assert_eq!(input.op_name, "DeletePublicAccessBlock");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket, None);
        assert_subresource(&input);
    }

    #[tokio::test]
    async fn from_put_bucket_public_access_block_serializes_xml_and_md5() {
        let request = PutBucketPublicAccessBlockRequest {
            bucket: Some("bucket".to_string()),
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        };

        let input = from_put_bucket_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketPublicAccessBlock");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            drain_input_body(&input).await,
            b"<PublicAccessBlockConfiguration><BlockPublicAccess>true</BlockPublicAccess>\
             </PublicAccessBlockConfiguration>"[..]
        );
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(
                calc_content_md5(
                    b"<PublicAccessBlockConfiguration><BlockPublicAccess>true</BlockPublicAccess>\
                      </PublicAccessBlockConfiguration>"
                )
                .as_str()
            )
        );
    }

    #[test]
    fn from_bucket_public_access_block_maps_the_subresource() {
        let request = GetBucketPublicAccessBlockRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let input = from_get_bucket_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketPublicAccessBlock");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_subresource(&input);

        let request = DeleteBucketPublicAccessBlockRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let input = from_delete_bucket_public_access_block(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucketPublicAccessBlock");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_subresource(&input);
    }

    #[test]
    fn from_bucket_public_access_block_requires_bucket_and_configuration() {
        let err =
            from_get_bucket_public_access_block(&GetBucketPublicAccessBlockRequest::default())
                .expect_err("bucket is required")
                .to_string();
        assert!(err.contains("bucket"), "{err}");

        let err = from_delete_bucket_public_access_block(
            &DeleteBucketPublicAccessBlockRequest::default(),
        )
        .expect_err("bucket is required")
        .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketPublicAccessBlockRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_public_access_block(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("public_access_block_configuration"), "{err}");

        let request = PutBucketPublicAccessBlockRequest {
            bucket: Some(String::new()),
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        };
        let err = from_put_bucket_public_access_block(&request)
            .expect_err("an empty bucket is not a bucket")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_public_access_block_merges_the_common_extension() {
        let mut request = GetPublicAccessBlockRequest::default();
        request.set_header("x-oss-security-token", "token-1234");
        request.set_parameter("publicAccessBlock", "override");

        let input = from_get_public_access_block(&request).unwrap();
        // The bag lands after the literal defaults, so a common entry replaces the subresource
        // the operation writes on its own.
        assert_eq!(
            input
                .parameters
                .get("publicAccessBlock")
                .map(String::as_str),
            Some("override")
        );
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );

        let mut request = PutBucketPublicAccessBlockRequest {
            bucket: Some("bucket".to_string()),
            public_access_block_configuration: Some(configuration(Some(true))),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        let input = from_put_bucket_public_access_block(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );
        assert_eq!(
            input
                .parameters
                .get("publicAccessBlock")
                .map(String::as_str),
            Some("")
        );
    }

    #[test]
    fn to_put_public_access_block_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_public_access_block(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));

        let output = output_with_headers([("x-oss-request-id", "id-1234")]);
        let result = to_delete_public_access_block(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_bucket_public_access_block_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_public_access_block(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));

        let output = output_with_headers([("x-oss-request-id", "id-1234")]);
        let result = to_delete_bucket_public_access_block(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_public_access_block_parses_the_flag() {
        let output = output_with_body(
            "<PublicAccessBlockConfiguration><BlockPublicAccess>true</BlockPublicAccess>\
             </PublicAccessBlockConfiguration>",
        );

        let result = to_get_public_access_block(output).unwrap();
        assert_eq!(
            result
                .public_access_block_configuration
                .as_ref()
                .expect("a configuration body")
                .block_public_access,
            Some(true)
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_public_access_block_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the element.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<PublicAccessBlockConfiguration>\n  \
             <BlockPublicAccess>false</BlockPublicAccess>\n</PublicAccessBlockConfiguration>\n",
        );

        let result = to_get_public_access_block(output).unwrap();
        assert_eq!(
            result
                .public_access_block_configuration
                .as_ref()
                .expect("a configuration body")
                .block_public_access,
            Some(false)
        );
    }

    #[test]
    fn to_get_public_access_block_reads_a_missing_flag_as_none() {
        let output = output_with_body("<PublicAccessBlockConfiguration />");

        let result = to_get_public_access_block(output).unwrap();
        assert_eq!(
            result
                .public_access_block_configuration
                .as_ref()
                .expect("a configuration body")
                .block_public_access,
            None
        );
    }

    #[test]
    fn to_get_public_access_block_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_public_access_block(output).unwrap();
        assert!(result.public_access_block_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_public_access_block_rejects_malformed_xml() {
        let output = output_with_body("<PublicAccessBlockConfiguration>");

        let err = to_get_public_access_block(output).expect_err("the body is malformed");
        assert!(err.to_string().contains("ill-formed"), "{err}");
    }

    #[test]
    fn to_get_bucket_public_access_block_parses_the_flag() {
        let output = output_with_body(
            "<PublicAccessBlockConfiguration><BlockPublicAccess>true</BlockPublicAccess>\
             </PublicAccessBlockConfiguration>",
        );

        let result = to_get_bucket_public_access_block(output).unwrap();
        assert_eq!(
            result
                .public_access_block_configuration
                .as_ref()
                .expect("a configuration body")
                .block_public_access,
            Some(true)
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_public_access_block_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_public_access_block(output).unwrap();
        assert!(result.public_access_block_configuration.is_none());
        assert_eq!(result.status(), 200);
    }
}
