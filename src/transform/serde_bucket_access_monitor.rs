//! Serde for bucket access monitor operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    AccessMonitorConfiguration, GetBucketAccessMonitorRequest, GetBucketAccessMonitorResult,
    PutBucketAccessMonitorRequest, PutBucketAccessMonitorResult,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_access_monitor(
    request: &PutBucketAccessMonitorRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The tracked status is the whole point of the request, so it is required.
    let configuration = match &request.access_monitor_configuration {
        Some(v) => v,
        None => {
            return Err(new_err_param_required("access_monitor_configuration"));
        }
    };
    let mut input = OperationInput {
        op_name: "PutBucketAccessMonitor".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("accessmonitor", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it; inserted
    // last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("AccessMonitorConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_access_monitor(
    mut output: OperationOutput,
) -> Result<PutBucketAccessMonitorResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketAccessMonitorResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_access_monitor(
    request: &GetBucketAccessMonitorRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketAccessMonitor".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("accessmonitor", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_access_monitor(
    mut output: OperationOutput,
) -> Result<GetBucketAccessMonitorResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketAccessMonitorResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.access_monitor_configuration = Some(quick_xml::de::from_str::<
            AccessMonitorConfiguration,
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

    fn configuration(status: Option<&str>) -> AccessMonitorConfiguration {
        AccessMonitorConfiguration {
            status: status.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn from_put_bucket_access_monitor_serializes_xml_and_md5() {
        let request = PutBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            access_monitor_configuration: Some(configuration(Some("Enabled"))),
            ..Default::default()
        };

        let input = from_put_bucket_access_monitor(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketAccessMonitor");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("accessmonitor").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<AccessMonitorConfiguration>\
                            <Status>Enabled</Status>\
                            </AccessMonitorConfiguration>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_access_monitor_writes_the_disabled_state() {
        let request = PutBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            access_monitor_configuration: Some(configuration(Some("Disabled"))),
            ..Default::default()
        };

        let input = from_put_bucket_access_monitor(&request).unwrap();
        // Turning tracking off is a write, not a delete, so the word has to reach the
        // service rather than be skipped.
        assert_eq!(
            drain_input_body(&input).await,
            b"<AccessMonitorConfiguration><Status>Disabled</Status></AccessMonitorConfiguration>"
                .as_slice()
        );
    }

    #[tokio::test]
    async fn from_put_bucket_access_monitor_carries_an_empty_configuration() {
        let request = PutBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            access_monitor_configuration: Some(AccessMonitorConfiguration::default()),
            ..Default::default()
        };

        let input = from_put_bucket_access_monitor(&request).unwrap();
        // The SDK describes the shape faithfully and leaves the rejection of a container
        // without a status to the service.
        assert_eq!(
            drain_input_body(&input).await,
            b"<AccessMonitorConfiguration/>".as_slice()
        );
    }

    #[test]
    fn from_put_bucket_access_monitor_requires_bucket_and_configuration() {
        let err = from_put_bucket_access_monitor(&PutBucketAccessMonitorRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_access_monitor(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("access_monitor_configuration"), "{err}");
    }

    #[test]
    fn from_get_bucket_access_monitor_maps_the_subresource() {
        let request = GetBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_access_monitor(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketAccessMonitor");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("accessmonitor").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_bucket_access_monitor_merges_the_common_extension() {
        let mut request = GetBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        request.set_parameter("accessmonitor", "override");

        let input = from_get_bucket_access_monitor(&request).unwrap();
        // The bag lands after the literal defaults, so a common entry replaces the
        // subresource the operation writes on its own.
        assert_eq!(
            input.parameters.get("accessmonitor").map(String::as_str),
            Some("override")
        );
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );

        let mut request = PutBucketAccessMonitorRequest {
            bucket: Some("bucket".to_string()),
            access_monitor_configuration: Some(configuration(Some("Enabled"))),
            ..Default::default()
        };
        request.set_header("x-oss-security-token", "token-1234");
        let input = from_put_bucket_access_monitor(&request).unwrap();
        assert_eq!(
            input.headers.get("x-oss-security-token"),
            Some("token-1234")
        );
        assert_eq!(
            input.parameters.get("accessmonitor").map(String::as_str),
            Some("")
        );
    }

    #[test]
    fn from_get_bucket_access_monitor_requires_bucket() {
        let err = from_get_bucket_access_monitor(&GetBucketAccessMonitorRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_access_monitor_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_access_monitor(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_access_monitor_parses_the_status() {
        let output = output_with_body(
            "<AccessMonitorConfiguration><Status>Enabled</Status></AccessMonitorConfiguration>",
        );

        let result = to_get_bucket_access_monitor(output).unwrap();
        assert_eq!(
            result
                .access_monitor_configuration
                .as_ref()
                .expect("a configuration body")
                .status
                .as_deref(),
            Some("Enabled")
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_access_monitor_reads_the_pretty_printed_service_body() {
        // The service wraps the answer in an XML declaration and indents the elements, and
        // it may add members the model does not carry.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<AccessMonitorConfiguration>\n  \
             <Status>Disabled</Status>\n  <AllowCopy>true</AllowCopy>\n\
             </AccessMonitorConfiguration>\n",
        );

        let result = to_get_bucket_access_monitor(output).unwrap();
        assert_eq!(
            result
                .access_monitor_configuration
                .as_ref()
                .expect("a configuration body")
                .status
                .as_deref(),
            Some("Disabled")
        );
    }

    #[test]
    fn to_get_bucket_access_monitor_reads_a_missing_status_as_none() {
        let output = output_with_body("<AccessMonitorConfiguration />");

        let result = to_get_bucket_access_monitor(output).unwrap();
        assert_eq!(
            result
                .access_monitor_configuration
                .as_ref()
                .expect("a configuration body")
                .status,
            None
        );
    }

    #[test]
    fn to_get_bucket_access_monitor_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_access_monitor(output).unwrap();
        assert!(result.access_monitor_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_access_monitor_rejects_malformed_xml() {
        let output = output_with_body("<AccessMonitorConfiguration>");

        let err = to_get_bucket_access_monitor(output).expect_err("the body is malformed");
        assert!(err.to_string().contains("ill-formed"), "{err}");
    }
}
