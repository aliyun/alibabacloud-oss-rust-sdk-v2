//! Serde for bucket CORS operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    CORSConfiguration, DeleteBucketCorsRequest, DeleteBucketCorsResult, GetBucketCorsRequest,
    GetBucketCorsResult, OptionObjectRequest, OptionObjectResult, PutBucketCorsRequest,
    PutBucketCorsResult,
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

pub(crate) fn from_option_object(
    request: &OptionObjectRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    require_non_empty("key", &request.key)?;
    // The family marks the same two headers required, so an incomplete preflight is refused here
    // instead of being sent.
    require_non_empty("origin", &request.origin)?;
    require_non_empty(
        "access_control_request_method",
        &request.access_control_request_method,
    )?;

    // The preflight carries no query parameter: unlike the bucket-side CORS operations it is not a
    // subresource request, and the answer arrives as response headers.
    let mut input = OperationInput {
        op_name: "OptionObject".to_string(),
        method: http::Method::OPTIONS,
        bucket: request.bucket.clone(),
        key: request.key.clone(),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    if let Some(v) = &request.origin {
        input.headers.insert("Origin", v);
    }
    if let Some(v) = &request.access_control_request_method {
        input.headers.insert("Access-Control-Request-Method", v);
    }
    if let Some(v) = &request.access_control_request_headers {
        input.headers.insert("Access-Control-Request-Headers", v);
    }
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_option_object(
    mut output: OperationOutput,
) -> Result<OptionObjectResult, Box<dyn std::error::Error + Send + Sync>> {
    // The answer is the header set alone, so the body is never parsed: a denied preflight simply
    // leaves the corresponding headers out.
    let mut result = OptionObjectResult::default();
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

    fn option_request() -> OptionObjectRequest {
        OptionObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("object".to_string()),
            origin: Some("http://example.com".to_string()),
            access_control_request_method: Some("PUT".to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn from_option_object_carries_the_preflight_headers_and_no_query() {
        let request = OptionObjectRequest {
            access_control_request_headers: Some("x-oss-test1,x-oss-test2".to_string()),
            ..option_request()
        };

        let input = from_option_object(&request).unwrap();
        assert_eq!(input.op_name, "OptionObject");
        assert_eq!(input.method, http::Method::OPTIONS);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(input.key.as_deref(), Some("object"));
        // The preflight asks the bucket's rules, so it names no subresource.
        assert!(input.parameters.is_empty());
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert_eq!(
            input.headers.get("Origin"),
            Some("http://example.com"),
            "the origin is sent under its own name, not an x-oss one"
        );
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
        assert!(input.body.is_none(), "the preflight is a body-less request");

        let mixed = input
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("access-control-request-method"))
            .expect("the request method header");
        assert_eq!(mixed.0, "Access-Control-Request-Method");
        assert_eq!(mixed.1, "PUT");
        assert_eq!(
            input.headers.get("Access-Control-Request-Headers"),
            Some("x-oss-test1,x-oss-test2")
        );
    }

    #[test]
    fn from_option_object_leaves_the_optional_headers_out() {
        let input = from_option_object(&option_request()).unwrap();
        assert!(
            !input.headers.contains_key("Access-Control-Request-Headers"),
            "an unset list carries no header"
        );
    }

    #[test]
    fn from_option_object_requires_the_preflight_fields() {
        let err = from_option_object(&OptionObjectRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("missing required field, bucket."), "{err}");

        let err = from_option_object(&OptionObjectRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        })
        .expect_err("key is required")
        .to_string();
        assert!(err.contains("missing required field, key."), "{err}");

        let mut request = option_request();
        request.origin = None;
        let err = from_option_object(&request)
            .expect_err("origin is required")
            .to_string();
        assert!(err.contains("missing required field, origin."), "{err}");

        let mut request = option_request();
        request.access_control_request_method = None;
        let err = from_option_object(&request)
            .expect_err("the request method is required")
            .to_string();
        assert!(
            err.contains("missing required field, access_control_request_method."),
            "{err}"
        );
    }

    #[test]
    fn from_option_object_merges_the_common_extension() {
        let mut request = option_request();
        request.set_header("Origin", "http://override.com");
        request.set_parameter("acl", "");

        let input = from_option_object(&request).unwrap();
        // The literal defaults come first, so the common bag can carry a new name, and the typed
        // property still wins over it.
        assert_eq!(input.headers.get("Origin"), Some("http://example.com"));
        assert_eq!(input.parameters.get("acl").map(String::as_str), Some(""));
    }

    #[test]
    fn to_option_object_reads_the_answer_from_the_headers() {
        let output = output_with_headers([
            ("x-oss-request-id", "id-1234"),
            ("Access-Control-Allow-Origin", "http://example.com"),
            ("Access-Control-Allow-Methods", "PUT, POST"),
            ("Access-Control-Allow-Headers", "x-oss-test1"),
            ("Access-Control-Expose-Headers", "x-oss-test2"),
            ("Access-Control-Max-Age", "60"),
        ]);

        let result = to_option_object(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(
            result.access_control_allow_origin(),
            Some("http://example.com")
        );
        assert_eq!(result.access_control_allow_methods(), Some("PUT, POST"));
        assert_eq!(result.access_control_allow_headers(), Some("x-oss-test1"));
        assert_eq!(result.access_control_expose_headers(), Some("x-oss-test2"));
        assert_eq!(result.access_control_max_age(), Some(60));
    }

    #[test]
    fn to_option_object_reports_a_denied_preflight_as_absent_headers() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_option_object(output).unwrap();
        assert_eq!(result.access_control_allow_origin(), None);
        assert_eq!(result.access_control_allow_methods(), None);
        assert_eq!(result.access_control_allow_headers(), None);
        assert_eq!(result.access_control_expose_headers(), None);
        assert_eq!(result.access_control_max_age(), None);
    }

    #[test]
    fn to_option_object_reads_an_unparsable_max_age_as_absent() {
        let output = output_with_headers([("Access-Control-Max-Age", "never")]);

        let result = to_option_object(output).unwrap();
        assert_eq!(result.access_control_max_age(), None);
    }
}
