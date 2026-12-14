//! Serde for bucket HTTPS configuration operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    GetBucketHttpsConfigRequest, GetBucketHttpsConfigResult, HttpsConfiguration,
    PutBucketHttpsConfigRequest, PutBucketHttpsConfigResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_https_config(
    request: &PutBucketHttpsConfigRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is the whole point of the request, so it is required.
    let configuration = match &request.https_configuration {
        Some(v) => v,
        None => {
            return Err(new_err_param_required("https_configuration"));
        }
    };
    let mut input = OperationInput {
        op_name: "PutBucketHttpsConfig".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("httpsConfig", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it; inserted last
    // so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("HttpsConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_https_config(
    mut output: OperationOutput,
) -> Result<PutBucketHttpsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketHttpsConfigResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_https_config(
    request: &GetBucketHttpsConfigRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketHttpsConfig".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("httpsConfig", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_https_config(
    mut output: OperationOutput,
) -> Result<GetBucketHttpsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketHttpsConfigResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.https_configuration =
            Some(quick_xml::de::from_str::<HttpsConfiguration>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CipherSuite, Tls};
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

    fn tls(enable: Option<bool>, versions: &[&str]) -> Tls {
        Tls {
            enable,
            tls_versions: versions.iter().map(|v| (*v).to_string()).collect(),
        }
    }

    #[tokio::test]
    async fn from_put_bucket_https_config_serializes_xml_and_md5() {
        let request = PutBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.2", "TLSv1.3"])),
                cipher_suite: None,
            }),
            ..Default::default()
        };

        let input = from_put_bucket_https_config(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketHttpsConfig");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("httpsConfig").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        // Every version is its own element, in the order it was written.
        let expected_xml = "<HttpsConfiguration>\
                            <TLS><Enable>true</Enable>\
                            <TLSVersion>TLSv1.2</TLSVersion>\
                            <TLSVersion>TLSv1.3</TLSVersion></TLS>\
                            </HttpsConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_https_config_writes_both_containers() {
        let request = PutBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.3"])),
                cipher_suite: Some(CipherSuite {
                    enable: Some(true),
                    strong_cipher_suite: Some(false),
                    custom_cipher_suites: vec!["ECDHE-ECDSA-AES128-GCM-SHA256".to_string()],
                    tls13_custom_cipher_suites: vec![
                        "TLS_AES_128_GCM_SHA256".to_string(),
                        "TLS_AES_256_GCM_SHA384".to_string(),
                    ],
                }),
            }),
            ..Default::default()
        };

        let input = from_put_bucket_https_config(&request).unwrap();
        let body = String::from_utf8(drain_input_body(&input).await).unwrap();
        assert!(body.starts_with("<HttpsConfiguration><TLS>"), "{body}");
        assert!(
            body.contains("<CipherSuite><Enable>true</Enable>"),
            "{body}"
        );
        assert!(
            body.contains("<StrongCipherSuite>false</StrongCipherSuite>"),
            "{body}"
        );
        assert!(
            body.contains("<CustomCipherSuite>ECDHE-ECDSA-AES128-GCM-SHA256</CustomCipherSuite>"),
            "{body}"
        );
        // Both repeated elements carry their own tag, so TLS 1.3 suites do not read back as
        // TLS 1.2 ones.
        assert!(
            body.contains(
                "<TLS13CustomCipherSuite>TLS_AES_128_GCM_SHA256</TLS13CustomCipherSuite>"
            ),
            "{body}"
        );
        assert!(
            body.contains(
                "<TLS13CustomCipherSuite>TLS_AES_256_GCM_SHA384</TLS13CustomCipherSuite>"
            ),
            "{body}"
        );
    }

    #[tokio::test]
    async fn from_put_bucket_https_config_writes_the_disabled_state() {
        let request = PutBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(false), &[])),
                cipher_suite: None,
            }),
            ..Default::default()
        };

        let input = from_put_bucket_https_config(&request).unwrap();
        // Turning management off is a write, so the flag has to reach the service rather
        // than be skipped, while an empty version list writes no element at all.
        assert_eq!(
            drain_input_body(&input).await,
            b"<HttpsConfiguration><TLS><Enable>false</Enable></TLS></HttpsConfiguration>"
                .as_slice()
        );
    }

    #[tokio::test]
    async fn from_put_bucket_https_config_carries_an_empty_configuration() {
        let request = PutBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            https_configuration: Some(HttpsConfiguration::default()),
            ..Default::default()
        };

        let input = from_put_bucket_https_config(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the judgement of an empty
        // container to the service.
        assert_eq!(
            drain_input_body(&input).await,
            b"<HttpsConfiguration/>".as_slice()
        );
    }

    #[test]
    fn from_put_bucket_https_config_requires_bucket_and_configuration() {
        let err = from_put_bucket_https_config(&PutBucketHttpsConfigRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_https_config(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("https_configuration"), "{err}");
    }

    #[test]
    fn from_get_bucket_https_config_maps_the_subresource() {
        let request = GetBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_https_config(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketHttpsConfig");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("httpsConfig").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_bucket_https_config_merges_the_common_extension() {
        let mut request = GetBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        request.set_parameter("httpsConfig", "override");

        let input = from_get_bucket_https_config(&request).unwrap();
        // The bag lands after the literal defaults, so a common entry replaces the
        // subresource the operation writes on its own.
        assert_eq!(
            input.parameters.get("httpsConfig").map(String::as_str),
            Some("override")
        );
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );

        let mut request = PutBucketHttpsConfigRequest {
            bucket: Some("bucket".to_string()),
            https_configuration: Some(HttpsConfiguration {
                tls: Some(tls(Some(true), &["TLSv1.2"])),
                cipher_suite: None,
            }),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        let input = from_put_bucket_https_config(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );
        assert_eq!(
            input.parameters.get("httpsConfig").map(String::as_str),
            Some("")
        );
    }

    #[test]
    fn from_get_bucket_https_config_requires_bucket() {
        let err = from_get_bucket_https_config(&GetBucketHttpsConfigRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_https_config_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_https_config(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_https_config_parses_both_containers() {
        let output = output_with_body(
            "<HttpsConfiguration><TLS><Enable>true</Enable><TLSVersion>TLSv1.2</TLSVersion>\
             <TLSVersion>TLSv1.3</TLSVersion></TLS><CipherSuite><Enable>true</Enable>\
             <StrongCipherSuite>true</StrongCipherSuite></CipherSuite></HttpsConfiguration>",
        );

        let result = to_get_bucket_https_config(output).unwrap();
        assert_eq!(result.status(), 200);
        let configuration = result
            .https_configuration
            .expect("an HttpsConfiguration body");
        let tls = configuration.tls.expect("a TLS container");
        assert_eq!(tls.enable, Some(true));
        assert_eq!(tls.tls_versions, ["TLSv1.2", "TLSv1.3"]);
        let cipher_suite = configuration.cipher_suite.expect("a CipherSuite container");
        assert_eq!(cipher_suite.enable, Some(true));
        assert_eq!(cipher_suite.strong_cipher_suite, Some(true));
        assert!(cipher_suite.custom_cipher_suites.is_empty());
    }

    #[test]
    fn to_get_bucket_https_config_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the elements.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<HttpsConfiguration>\n  <TLS>\n    \
             <Enable>false</Enable>\n  </TLS>\n</HttpsConfiguration>\n",
        );

        let result = to_get_bucket_https_config(output).unwrap();
        let tls = result
            .https_configuration
            .expect("an HttpsConfiguration body")
            .tls
            .expect("a TLS container");
        assert_eq!(tls.enable, Some(false));
        assert!(tls.tls_versions.is_empty());
    }

    #[test]
    fn to_get_bucket_https_config_reads_missing_containers_as_none() {
        let output = output_with_body("<HttpsConfiguration />");

        let result = to_get_bucket_https_config(output).unwrap();
        let configuration = result
            .https_configuration
            .expect("an HttpsConfiguration body");
        assert!(configuration.tls.is_none());
        assert!(configuration.cipher_suite.is_none());
    }

    #[test]
    fn to_get_bucket_https_config_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_https_config(output).unwrap();
        assert!(result.https_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_https_config_rejects_malformed_xml() {
        let output = output_with_body("<HttpsConfiguration>");

        let err = to_get_bucket_https_config(output).expect_err("the body is malformed");
        assert!(err.to_string().contains("ill-formed"), "{err}");
    }
}
