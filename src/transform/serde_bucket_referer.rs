//! Serde for bucket referer operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    GetBucketRefererRequest, GetBucketRefererResult, PutBucketRefererRequest,
    PutBucketRefererResult, RefererConfiguration,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_referer(
    request: &PutBucketRefererRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is the whole point of the request, so it is required.
    let configuration = match &request.referer_configuration {
        Some(v) => v,
        None => return Err(new_err_param_required("referer_configuration")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketReferer".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("referer", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it;
    // inserted last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("RefererConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_referer(
    mut output: OperationOutput,
) -> Result<PutBucketRefererResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketRefererResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_referer(
    request: &GetBucketRefererRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketReferer".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("referer", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_referer(
    mut output: OperationOutput,
) -> Result<GetBucketRefererResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketRefererResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.referer_configuration =
            Some(quick_xml::de::from_str::<RefererConfiguration>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{RefererBlacklist, RefererList};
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
    async fn from_put_bucket_referer_serializes_xml_and_md5() {
        let request = PutBucketRefererRequest {
            bucket: Some("bucket".to_string()),
            referer_configuration: Some(RefererConfiguration {
                allow_empty_referer: Some(false),
                allow_truncate_query_string: Some(true),
                truncate_path: Some(true),
                referer_list: Some(RefererList {
                    referers: vec![
                        "http://www.aliyun.com".to_string(),
                        "https://www.aliyun.com".to_string(),
                        "http://www.*.com".to_string(),
                    ],
                }),
                referer_blacklist: Some(RefererBlacklist {
                    referers: vec!["http://www.refuse.com".to_string()],
                }),
            }),
            ..Default::default()
        };

        let input = from_put_bucket_referer(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketReferer");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("referer").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<RefererConfiguration><AllowEmptyReferer>false</AllowEmptyReferer>\
             <AllowTruncateQueryString>true</AllowTruncateQueryString><TruncatePath>true</TruncatePath>\
             <RefererList><Referer>http://www.aliyun.com</Referer><Referer>https://www.aliyun.com</Referer>\
             <Referer>http://www.*.com</Referer></RefererList>\
             <RefererBlacklist><Referer>http://www.refuse.com</Referer></RefererBlacklist>\
             </RefererConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_referer_skips_the_unset_fields() {
        let request = PutBucketRefererRequest {
            bucket: Some("bucket".to_string()),
            referer_configuration: Some(RefererConfiguration {
                allow_empty_referer: Some(false),
                referer_list: Some(RefererList {
                    referers: vec![String::new()],
                }),
                ..Default::default()
            }),
            ..Default::default()
        };

        let input = from_put_bucket_referer(&request).unwrap();
        // An empty referer serializes self-closed, which the service reads as empty.
        let expected_xml = "<RefererConfiguration><AllowEmptyReferer>false</AllowEmptyReferer>\
             <RefererList><Referer/></RefererList></RefererConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_bucket_referer_requires_bucket_and_configuration() {
        let err = from_put_bucket_referer(&PutBucketRefererRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketRefererRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_referer(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("referer_configuration"), "{err}");
    }

    #[test]
    fn from_get_bucket_referer_maps_the_subresource() {
        let request = GetBucketRefererRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_referer(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketReferer");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("referer").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_referer_requires_bucket() {
        let err = from_get_bucket_referer(&GetBucketRefererRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_referer_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_referer(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_referer_parses_the_configuration() {
        let output = output_with_body(
            "<RefererConfiguration>\
               <AllowEmptyReferer>false</AllowEmptyReferer>\
               <AllowTruncateQueryString>true</AllowTruncateQueryString>\
               <TruncatePath>true</TruncatePath>\
               <RefererList>\
                 <Referer>http://www.aliyun.com</Referer>\
                 <Referer>https://www.?.aliyuncs.com</Referer>\
               </RefererList>\
               <RefererBlacklist><Referer>http://www.refuse.com</Referer></RefererBlacklist>\
             </RefererConfiguration>",
        );

        let result = to_get_bucket_referer(output).unwrap();
        let config = result
            .referer_configuration
            .as_ref()
            .expect("a configuration body");
        assert_eq!(config.allow_empty_referer, Some(false));
        assert_eq!(config.allow_truncate_query_string, Some(true));
        assert_eq!(config.truncate_path, Some(true));
        assert_eq!(
            config.referer_list.as_ref().expect("a whitelist").referers,
            vec![
                "http://www.aliyun.com".to_string(),
                "https://www.?.aliyuncs.com".to_string()
            ]
        );
        assert_eq!(
            config
                .referer_blacklist
                .as_ref()
                .expect("a blacklist")
                .referers,
            vec!["http://www.refuse.com".to_string()]
        );
        assert!(!result.allow_empty_referer());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_referer_reads_the_allow_flag() {
        let output = output_with_body(
            "<RefererConfiguration><AllowEmptyReferer>true</AllowEmptyReferer></RefererConfiguration>",
        );

        let result = to_get_bucket_referer(output).unwrap();
        let config = result
            .referer_configuration
            .as_ref()
            .expect("a configuration body");
        assert!(result.allow_empty_referer());
        assert_eq!(config.allow_truncate_query_string, None);
        assert!(config.referer_list.is_none());
        assert!(config.referer_blacklist.is_none());
    }

    #[test]
    fn to_get_bucket_referer_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_referer(output).unwrap();
        assert!(result.referer_configuration.is_none());
        assert!(!result.allow_empty_referer());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_referer_rejects_malformed_xml() {
        to_get_bucket_referer(output_with_body("<RefererConfiguration"))
            .expect_err("malformed body");
    }
}
