//! Serde for bucket request payment operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    GetBucketRequestPaymentRequest, GetBucketRequestPaymentResult, PutBucketRequestPaymentRequest,
    PutBucketRequestPaymentResult, RequestPaymentConfiguration,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_request_payment(
    request: &PutBucketRequestPaymentRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is the whole point of the request, so it is required.
    let configuration = match &request.request_payment_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("request_payment_configuration")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketRequestPayment".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("requestPayment", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it; inserted
    // last so it always wins.
    let xml_body =
        quick_xml::se::to_string_with_root("RequestPaymentConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_request_payment(
    mut output: OperationOutput,
) -> Result<PutBucketRequestPaymentResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketRequestPaymentResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_request_payment(
    request: &GetBucketRequestPaymentRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketRequestPayment".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("requestPayment", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_request_payment(
    mut output: OperationOutput,
) -> Result<GetBucketRequestPaymentResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketRequestPaymentResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.request_payment_configuration = Some(quick_xml::de::from_str::<
            RequestPaymentConfiguration,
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

    fn configuration(payer: Option<&str>) -> RequestPaymentConfiguration {
        RequestPaymentConfiguration {
            payer: payer.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn from_put_bucket_request_payment_serializes_xml_and_md5() {
        let request = PutBucketRequestPaymentRequest {
            bucket: Some("bucket".to_string()),
            request_payment_configuration: Some(configuration(Some("Requester"))),
            ..Default::default()
        };

        let input = from_put_bucket_request_payment(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketRequestPayment");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("requestPayment").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml =
            "<RequestPaymentConfiguration><Payer>Requester</Payer></RequestPaymentConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_request_payment_carries_an_empty_configuration() {
        let request = PutBucketRequestPaymentRequest {
            bucket: Some("bucket".to_string()),
            request_payment_configuration: Some(RequestPaymentConfiguration::default()),
            ..Default::default()
        };

        let input = from_put_bucket_request_payment(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the rejection of a
        // configuration without a payer to the service.
        let expected_xml = "<RequestPaymentConfiguration/>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_bucket_request_payment_requires_bucket_and_configuration() {
        let err = from_put_bucket_request_payment(&PutBucketRequestPaymentRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketRequestPaymentRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_request_payment(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("request_payment_configuration"), "{err}");
    }

    #[test]
    fn from_get_bucket_request_payment_maps_the_subresource() {
        let request = GetBucketRequestPaymentRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_request_payment(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketRequestPayment");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("requestPayment").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_request_payment_requires_bucket() {
        let err = from_get_bucket_request_payment(&GetBucketRequestPaymentRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_request_payment_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_request_payment(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_request_payment_parses_the_payer() {
        let output = output_with_body(
            "<RequestPaymentConfiguration><Payer>Requester</Payer></RequestPaymentConfiguration>",
        );

        let result = to_get_bucket_request_payment(output).unwrap();
        assert_eq!(
            result
                .request_payment_configuration
                .as_ref()
                .expect("a configuration body")
                .payer
                .as_deref(),
            Some("Requester")
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_request_payment_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the element.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<RequestPaymentConfiguration>\n  \
             <Payer>BucketOwner</Payer>\n</RequestPaymentConfiguration>\n",
        );

        let result = to_get_bucket_request_payment(output).unwrap();
        assert_eq!(
            result
                .request_payment_configuration
                .as_ref()
                .expect("a configuration body")
                .payer
                .as_deref(),
            Some("BucketOwner")
        );
    }

    #[test]
    fn to_get_bucket_request_payment_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_request_payment(output).unwrap();
        assert!(result.request_payment_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_request_payment_rejects_malformed_xml() {
        let output = output_with_body("<RequestPaymentConfiguration>");

        let err = to_get_bucket_request_payment(output).expect_err("the body is malformed");
        assert!(
            err.to_string().contains("RequestPaymentConfiguration"),
            "{err}"
        );
    }
}
