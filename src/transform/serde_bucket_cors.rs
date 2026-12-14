//! Serde for bucket CORS operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    CORSConfiguration, DeleteBucketCorsRequest, DeleteBucketCorsResult, GetBucketCorsRequest,
    GetBucketCorsResult, PutBucketCorsRequest, PutBucketCorsResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_cors(
    request: &PutBucketCorsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is the whole point of the request, so it is required.
    let configuration = match &request.cors_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("cors_configuration")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketCors".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("cors", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it;
    // inserted last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("CORSConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_cors(
    mut output: OperationOutput,
) -> Result<PutBucketCorsResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketCorsResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_cors(
    request: &GetBucketCorsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketCors".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("cors", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_cors(
    mut output: OperationOutput,
) -> Result<GetBucketCorsResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketCorsResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.cors_configuration = Some(quick_xml::de::from_str::<CORSConfiguration>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_bucket_cors(
    request: &DeleteBucketCorsRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteBucketCors".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        parameters: params([("cors", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket_cors(
    mut output: OperationOutput,
) -> Result<DeleteBucketCorsResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketCorsResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CORSRule;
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
    async fn from_put_bucket_cors_serializes_xml_and_md5() {
        let request = PutBucketCorsRequest {
            bucket: Some("bucket".to_string()),
            cors_configuration: Some(CORSConfiguration {
                cors_rules: vec![
                    CORSRule {
                        allowed_origins: vec!["*".to_string()],
                        allowed_methods: vec!["PUT".to_string(), "GET".to_string()],
                        allowed_headers: vec!["Authorization".to_string()],
                        ..Default::default()
                    },
                    CORSRule {
                        allowed_origins: vec![
                            "http://example.com".to_string(),
                            "http://example.net".to_string(),
                        ],
                        allowed_methods: vec!["GET".to_string()],
                        allowed_headers: vec!["Authorization".to_string()],
                        expose_headers: vec!["x-oss-test".to_string(), "x-oss-test1".to_string()],
                        max_age_seconds: Some(100),
                    },
                ],
                response_vary: Some(false),
            }),
            ..Default::default()
        };

        let input = from_put_bucket_cors(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketCors");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.parameters.get("cors").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<CORSConfiguration><CORSRule><AllowedOrigin>*</AllowedOrigin>\
             <AllowedMethod>PUT</AllowedMethod><AllowedMethod>GET</AllowedMethod>\
             <AllowedHeader>Authorization</AllowedHeader></CORSRule>\
             <CORSRule><AllowedOrigin>http://example.com</AllowedOrigin>\
             <AllowedOrigin>http://example.net</AllowedOrigin>\
             <AllowedMethod>GET</AllowedMethod>\
             <AllowedHeader>Authorization</AllowedHeader>\
             <ExposeHeader>x-oss-test</ExposeHeader><ExposeHeader>x-oss-test1</ExposeHeader>\
             <MaxAgeSeconds>100</MaxAgeSeconds></CORSRule>\
             <ResponseVary>false</ResponseVary></CORSConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_cors_skips_the_unset_fields() {
        let request = PutBucketCorsRequest {
            bucket: Some("bucket".to_string()),
            cors_configuration: Some(CORSConfiguration {
                cors_rules: vec![CORSRule {
                    allowed_origins: vec!["*".to_string()],
                    allowed_methods: vec!["PUT".to_string(), "GET".to_string()],
                    ..Default::default()
                }],
                ..Default::default()
            }),
            ..Default::default()
        };

        let input = from_put_bucket_cors(&request).unwrap();
        // An empty list and an unset flag carry no element.
        let expected_xml = "<CORSConfiguration><CORSRule><AllowedOrigin>*</AllowedOrigin>\
             <AllowedMethod>PUT</AllowedMethod><AllowedMethod>GET</AllowedMethod>\
             </CORSRule></CORSConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_bucket_cors_requires_bucket_and_configuration() {
        let err = from_put_bucket_cors(&PutBucketCorsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketCorsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_cors(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("cors_configuration"), "{err}");
    }

    #[test]
    fn from_get_bucket_cors_maps_the_subresource() {
        let request = GetBucketCorsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_cors(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketCors");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.parameters.get("cors").map(String::as_str), Some(""));
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_cors_requires_bucket() {
        let err = from_get_bucket_cors(&GetBucketCorsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_delete_bucket_cors_maps_the_subresource() {
        let request = DeleteBucketCorsRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_bucket_cors(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucketCors");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.parameters.get("cors").map(String::as_str), Some(""));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_bucket_cors_requires_bucket() {
        let err = from_delete_bucket_cors(&DeleteBucketCorsRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_cors_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_cors(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_delete_bucket_cors_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_delete_bucket_cors(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_cors_parses_the_configuration() {
        let output = output_with_body(
            "<CORSConfiguration>\
               <CORSRule>\
                 <AllowedOrigin>*</AllowedOrigin>\
                 <AllowedMethod>PUT</AllowedMethod>\
                 <AllowedMethod>GET</AllowedMethod>\
                 <AllowedHeader>Authorization</AllowedHeader>\
               </CORSRule>\
               <CORSRule>\
                 <AllowedOrigin>http://example.com</AllowedOrigin>\
                 <AllowedOrigin>http://example.net</AllowedOrigin>\
                 <AllowedMethod>GET</AllowedMethod>\
                 <AllowedHeader>Authorization</AllowedHeader>\
                 <ExposeHeader>x-oss-test</ExposeHeader>\
                 <ExposeHeader>x-oss-test1</ExposeHeader>\
                 <MaxAgeSeconds>100</MaxAgeSeconds>\
               </CORSRule>\
               <ResponseVary>false</ResponseVary>\
             </CORSConfiguration>",
        );

        let result = to_get_bucket_cors(output).unwrap();
        let configuration = result
            .cors_configuration
            .as_ref()
            .expect("a configuration body");
        assert_eq!(configuration.cors_rules.len(), 2);
        assert_eq!(
            configuration.cors_rules[0].allowed_origins,
            vec!["*".to_string()]
        );
        assert_eq!(
            configuration.cors_rules[0].allowed_methods,
            vec!["PUT".to_string(), "GET".to_string()]
        );
        assert_eq!(
            configuration.cors_rules[0].allowed_headers,
            vec!["Authorization".to_string()]
        );
        assert!(configuration.cors_rules[0].expose_headers.is_empty());
        assert_eq!(configuration.cors_rules[0].max_age_seconds, None);
        assert_eq!(
            configuration.cors_rules[1].allowed_origins,
            vec![
                "http://example.com".to_string(),
                "http://example.net".to_string()
            ]
        );
        assert_eq!(
            configuration.cors_rules[1].expose_headers,
            vec!["x-oss-test".to_string(), "x-oss-test1".to_string()]
        );
        assert_eq!(configuration.cors_rules[1].max_age_seconds, Some(100));
        assert_eq!(configuration.response_vary, Some(false));
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_cors_parses_a_single_element_as_a_list() {
        let output = output_with_body(
            "<CORSConfiguration><CORSRule><AllowedOrigin>*</AllowedOrigin>\
             <AllowedMethod>GET</AllowedMethod></CORSRule></CORSConfiguration>",
        );

        let result = to_get_bucket_cors(output).unwrap();
        let configuration = result
            .cors_configuration
            .as_ref()
            .expect("a configuration body");
        let rule = &configuration.cors_rules[0];
        assert_eq!(rule.allowed_origins, vec!["*".to_string()]);
        assert_eq!(rule.allowed_methods, vec!["GET".to_string()]);
        assert!(rule.expose_headers.is_empty());
        assert_eq!(
            result.cors_configuration.as_ref().unwrap().response_vary,
            None
        );
    }

    #[test]
    fn to_get_bucket_cors_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_cors(output).unwrap();
        assert!(result.cors_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_cors_rejects_malformed_xml() {
        to_get_bucket_cors(output_with_body("<CORSConfiguration")).expect_err("malformed body");
    }
}
