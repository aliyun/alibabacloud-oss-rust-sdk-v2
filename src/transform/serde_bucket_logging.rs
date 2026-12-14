//! Serde for bucket logging operations.

use super::{fill_common, merge_common, params, require_non_empty, take_buffered_body};
use crate::Headers;
use crate::models::{
    BucketLoggingStatus, DeleteBucketLoggingRequest, DeleteBucketLoggingResult,
    DeleteUserDefinedLogFieldsConfigRequest, DeleteUserDefinedLogFieldsConfigResult,
    GetBucketLoggingRequest, GetBucketLoggingResult, GetUserDefinedLogFieldsConfigRequest,
    GetUserDefinedLogFieldsConfigResult, PutBucketLoggingRequest, PutBucketLoggingResult,
    PutUserDefinedLogFieldsConfigRequest, PutUserDefinedLogFieldsConfigResult,
    UserDefinedLogFieldsConfiguration,
};
use crate::utils::{EMPTY_CONTENT_MD5, calc_content_md5};
use crate::{OperationInput, OperationOutput, RequestBody, new_err_param_required};

pub(crate) fn from_put_bucket_logging(
    request: &PutBucketLoggingRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is the whole point of the request, so it is required. An
    // empty container is still accepted, and it is how logging gets switched off.
    let status = match &request.bucket_logging_status {
        Some(v) => v,
        None => return Err(new_err_param_required("bucket_logging_status")),
    };
    let mut input = OperationInput {
        op_name: "PutBucketLogging".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("logging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it;
    // inserted last so it always wins.
    let xml_body = quick_xml::se::to_string_with_root("BucketLoggingStatus", status)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_bucket_logging(
    mut output: OperationOutput,
) -> Result<PutBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutBucketLoggingResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_bucket_logging(
    request: &GetBucketLoggingRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetBucketLogging".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("logging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_bucket_logging(
    mut output: OperationOutput,
) -> Result<GetBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetBucketLoggingResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.bucket_logging_status =
            Some(quick_xml::de::from_str::<BucketLoggingStatus>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_bucket_logging(
    request: &DeleteBucketLoggingRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteBucketLogging".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        parameters: params([("logging", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_bucket_logging(
    mut output: OperationOutput,
) -> Result<DeleteBucketLoggingResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteBucketLoggingResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_put_user_defined_log_fields_config(
    request: &PutUserDefinedLogFieldsConfigRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    // The configuration is the whole point of the request, so it is required.
    let configuration = match &request.user_defined_log_fields_configuration {
        Some(v) => v,
        None => {
            return Err(new_err_param_required(
                "user_defined_log_fields_configuration",
            ));
        }
    };
    let mut input = OperationInput {
        op_name: "PutUserDefinedLogFieldsConfig".to_string(),
        method: http::Method::PUT,
        bucket: request.bucket.clone(),
        parameters: params([("userDefinedLogFieldsConfig", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);

    // The configuration is the XML body, and Content-MD5 is computed from it;
    // inserted last so it always wins.
    let xml_body =
        quick_xml::se::to_string_with_root("UserDefinedLogFieldsConfiguration", configuration)?;
    let md5 = calc_content_md5(xml_body.as_bytes());
    input.body = Some(RequestBody::from_string(xml_body));
    input.headers.insert("Content-MD5", md5);

    Ok(input)
}

pub(crate) fn to_put_user_defined_log_fields_config(
    mut output: OperationOutput,
) -> Result<PutUserDefinedLogFieldsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = PutUserDefinedLogFieldsConfigResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

pub(crate) fn from_get_user_defined_log_fields_config(
    request: &GetUserDefinedLogFieldsConfigRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "GetUserDefinedLogFieldsConfig".to_string(),
        method: http::Method::GET,
        bucket: request.bucket.clone(),
        parameters: params([("userDefinedLogFieldsConfig", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_get_user_defined_log_fields_config(
    mut output: OperationOutput,
) -> Result<GetUserDefinedLogFieldsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = GetUserDefinedLogFieldsConfigResult::default();
    let body_data = take_buffered_body(&mut output);
    if !body_data.is_empty() {
        let data_str = String::from_utf8_lossy(&body_data);
        result.user_defined_log_fields_configuration =
            Some(quick_xml::de::from_str::<UserDefinedLogFieldsConfiguration>(&data_str)?);
    }

    fill_common(&mut result.status, &mut result.headers, &mut output);

    Ok(result)
}

pub(crate) fn from_delete_user_defined_log_fields_config(
    request: &DeleteUserDefinedLogFieldsConfigRequest,
) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
    require_non_empty("bucket", &request.bucket)?;
    let mut input = OperationInput {
        op_name: "DeleteUserDefinedLogFieldsConfig".to_string(),
        method: http::Method::DELETE,
        bucket: request.bucket.clone(),
        parameters: params([("userDefinedLogFieldsConfig", "")]),
        headers: Headers::from_iter([("Content-Type", "application/xml")]),
        ..Default::default()
    };

    // Common extension first, then typed properties (typed wins).
    merge_common(&mut input, &request.common);
    // Always carry Content-MD5; no body → empty-body digest.
    input.headers.insert("Content-MD5", EMPTY_CONTENT_MD5);

    Ok(input)
}

pub(crate) fn to_delete_user_defined_log_fields_config(
    mut output: OperationOutput,
) -> Result<DeleteUserDefinedLogFieldsConfigResult, Box<dyn std::error::Error + Send + Sync>> {
    let mut result = DeleteUserDefinedLogFieldsConfigResult::default();
    fill_common(&mut result.status, &mut result.headers, &mut output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{LoggingEnabled, LoggingHeaderSet, LoggingParamSet};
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
    async fn from_put_bucket_logging_serializes_xml_and_md5() {
        let request = PutBucketLoggingRequest {
            bucket: Some("bucket".to_string()),
            bucket_logging_status: Some(BucketLoggingStatus {
                logging_enabled: Some(LoggingEnabled {
                    target_bucket: Some("target-bucket".to_string()),
                    target_prefix: Some("log-".to_string()),
                    logging_role: Some("AliyunOSSLoggingDefaultRole".to_string()),
                }),
            }),
            ..Default::default()
        };

        let input = from_put_bucket_logging(&request).unwrap();
        assert_eq!(input.op_name, "PutBucketLogging");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("logging").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));

        let expected_xml = "<BucketLoggingStatus><LoggingEnabled>\
             <TargetBucket>target-bucket</TargetBucket><TargetPrefix>log-</TargetPrefix>\
             <LoggingRole>AliyunOSSLoggingDefaultRole</LoggingRole>\
             </LoggingEnabled></BucketLoggingStatus>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_bucket_logging_skips_the_unset_fields() {
        let request = PutBucketLoggingRequest {
            bucket: Some("bucket".to_string()),
            bucket_logging_status: Some(BucketLoggingStatus {
                logging_enabled: Some(LoggingEnabled {
                    target_bucket: Some("target-bucket".to_string()),
                    ..Default::default()
                }),
            }),
            ..Default::default()
        };

        let input = from_put_bucket_logging(&request).unwrap();
        // Only the prefix and the role are missing, so they carry no element.
        let expected_xml = "<BucketLoggingStatus><LoggingEnabled>\
             <TargetBucket>target-bucket</TargetBucket>\
             </LoggingEnabled></BucketLoggingStatus>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[tokio::test]
    async fn from_put_bucket_logging_carries_an_empty_container() {
        let request = PutBucketLoggingRequest {
            bucket: Some("bucket".to_string()),
            bucket_logging_status: Some(BucketLoggingStatus::default()),
            ..Default::default()
        };

        let input = from_put_bucket_logging(&request).unwrap();
        // An absent LoggingEnabled element is what switches logging off, and an
        // empty container serializes to the self-closing form.
        let expected_xml = "<BucketLoggingStatus/>";
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_bucket_logging_requires_bucket_and_status() {
        let err = from_put_bucket_logging(&PutBucketLoggingRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutBucketLoggingRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_bucket_logging(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(err.contains("bucket_logging_status"), "{err}");
    }

    #[test]
    fn from_get_bucket_logging_maps_the_subresource() {
        let request = GetBucketLoggingRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_bucket_logging(&request).unwrap();
        assert_eq!(input.op_name, "GetBucketLogging");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("logging").map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_get_bucket_logging_requires_bucket() {
        let err = from_get_bucket_logging(&GetBucketLoggingRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn from_delete_bucket_logging_maps_the_subresource() {
        let request = DeleteBucketLoggingRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_bucket_logging(&request).unwrap();
        assert_eq!(input.op_name, "DeleteBucketLogging");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input.parameters.get("logging").map(String::as_str),
            Some("")
        );
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_bucket_logging_requires_bucket() {
        let err = from_delete_bucket_logging(&DeleteBucketLoggingRequest::default())
            .expect_err("bucket is required")
            .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_bucket_logging_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_bucket_logging(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_delete_bucket_logging_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_delete_bucket_logging(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_bucket_logging_parses_the_enabled_container() {
        let output = output_with_body(
            "<BucketLoggingStatus>\
               <LoggingEnabled>\
                 <TargetBucket>target-bucket</TargetBucket>\
                 <TargetPrefix>log-</TargetPrefix>\
                 <LoggingRole>AliyunOSSLoggingDefaultRole</LoggingRole>\
               </LoggingEnabled>\
             </BucketLoggingStatus>",
        );

        let result = to_get_bucket_logging(output).unwrap();
        let status = result
            .bucket_logging_status
            .as_ref()
            .expect("a status body");
        let enabled = status.logging_enabled.as_ref().expect("logging is on");
        assert_eq!(enabled.target_bucket.as_deref(), Some("target-bucket"));
        assert_eq!(enabled.target_prefix.as_deref(), Some("log-"));
        assert_eq!(
            enabled.logging_role.as_deref(),
            Some("AliyunOSSLoggingDefaultRole")
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_bucket_logging_parses_a_disabled_bucket() {
        let output = output_with_body("<BucketLoggingStatus></BucketLoggingStatus>");

        let result = to_get_bucket_logging(output).unwrap();
        let status = result
            .bucket_logging_status
            .as_ref()
            .expect("a status body");
        // The absence of the element is the answer: logging is off.
        assert!(status.logging_enabled.is_none());
    }

    #[test]
    fn to_get_bucket_logging_reads_an_empty_container_as_disabled() {
        // A bucket that never enabled logging keeps the element and leaves it empty.
        let output = output_with_body(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<BucketLoggingStatus>\n  \
             <LoggingEnabled />\n</BucketLoggingStatus>\n",
        );

        let result = to_get_bucket_logging(output).unwrap();
        let enabled = result
            .bucket_logging_status
            .as_ref()
            .and_then(|status| status.logging_enabled.as_ref())
            .expect("the empty container");
        assert_eq!(enabled.target_bucket, None);
        assert_eq!(enabled.target_prefix, None);
        assert_eq!(enabled.logging_role, None);
    }

    #[test]
    fn to_get_bucket_logging_ignores_the_extra_service_elements() {
        let output = output_with_body(
            "<BucketLoggingStatus><LoggingEnabled>\
               <TargetBucket>target-bucket</TargetBucket>\
               <TargetPrefix>log-</TargetPrefix>\
               <LoggingRole></LoggingRole>\
               <PushSuccessMarker>false</PushSuccessMarker>\
               <ObjectKeyFormat>Flat</ObjectKeyFormat>\
               <TargetSuffix><UseRandomPart>false</UseRandomPart></TargetSuffix>\
             </LoggingEnabled></BucketLoggingStatus>",
        );

        let result = to_get_bucket_logging(output).unwrap();
        let enabled = result
            .bucket_logging_status
            .as_ref()
            .unwrap()
            .logging_enabled
            .as_ref()
            .expect("logging is on");
        assert_eq!(enabled.target_bucket.as_deref(), Some("target-bucket"));
        assert_eq!(enabled.target_prefix.as_deref(), Some("log-"));
        // An element the service always echoes carries an empty value, not a role.
        assert_eq!(enabled.logging_role.as_deref(), Some(""));
    }

    #[test]
    fn to_get_bucket_logging_keeps_the_partial_prefix() {
        let output = output_with_body(
            "<BucketLoggingStatus><LoggingEnabled>\
             <TargetBucket>target-bucket</TargetBucket><TargetPrefix></TargetPrefix>\
             </LoggingEnabled></BucketLoggingStatus>",
        );

        let result = to_get_bucket_logging(output).unwrap();
        let enabled = result
            .bucket_logging_status
            .as_ref()
            .unwrap()
            .logging_enabled
            .as_ref()
            .expect("logging is on");
        assert_eq!(enabled.target_bucket.as_deref(), Some("target-bucket"));
        // An empty prefix round-trips as an empty value, not as a missing one.
        assert_eq!(enabled.target_prefix.as_deref(), Some(""));
        assert_eq!(enabled.logging_role, None);
    }

    #[test]
    fn to_get_bucket_logging_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_bucket_logging(output).unwrap();
        assert!(result.bucket_logging_status.is_none());
        assert_eq!(result.status(), 200);
    }

    #[tokio::test]
    async fn from_put_log_fields_serializes_xml_and_md5() {
        let request = PutUserDefinedLogFieldsConfigRequest {
            bucket: Some("bucket".to_string()),
            user_defined_log_fields_configuration: Some(UserDefinedLogFieldsConfiguration {
                header_set: Some(LoggingHeaderSet {
                    headers: vec!["header1".to_string(), "header2".to_string()],
                }),
                param_set: Some(LoggingParamSet {
                    parameters: vec!["param1".to_string()],
                }),
            }),
            ..Default::default()
        };

        let input = from_put_user_defined_log_fields_config(&request).unwrap();
        assert_eq!(input.op_name, "PutUserDefinedLogFieldsConfig");
        assert_eq!(input.method, http::Method::PUT);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input
                .parameters
                .get("userDefinedLogFieldsConfig")
                .map(String::as_str),
            Some("")
        );
        assert_eq!(input.headers.get("Content-Type"), Some("application/xml"));
        // The leaf elements are lowercase, unlike the PascalCase containers.
        let expected_xml = concat!(
            "<UserDefinedLogFieldsConfiguration>",
            "<HeaderSet><header>header1</header><header>header2</header></HeaderSet>",
            "<ParamSet><parameter>param1</parameter></ParamSet>",
            "</UserDefinedLogFieldsConfiguration>"
        );
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
        assert_eq!(
            input.headers.get("Content-MD5"),
            Some(calc_content_md5(expected_xml.as_bytes()).as_str())
        );
    }

    #[tokio::test]
    async fn from_put_log_fields_skips_the_unset_sets() {
        let request = PutUserDefinedLogFieldsConfigRequest {
            bucket: Some("bucket".to_string()),
            user_defined_log_fields_configuration: Some(UserDefinedLogFieldsConfiguration {
                header_set: Some(LoggingHeaderSet {
                    headers: vec!["header1".to_string()],
                }),
                ..Default::default()
            }),
            ..Default::default()
        };

        let input = from_put_user_defined_log_fields_config(&request).unwrap();
        // No parameter set means no ParamSet element at all, not an empty one.
        let expected_xml = concat!(
            "<UserDefinedLogFieldsConfiguration>",
            "<HeaderSet><header>header1</header></HeaderSet>",
            "</UserDefinedLogFieldsConfiguration>"
        );
        assert_eq!(drain_input_body(&input).await, expected_xml.as_bytes());
    }

    #[test]
    fn from_put_log_fields_requires_bucket_and_configuration() {
        let err = from_put_user_defined_log_fields_config(
            &PutUserDefinedLogFieldsConfigRequest::default(),
        )
        .expect_err("bucket is required")
        .to_string();
        assert!(err.contains("bucket"), "{err}");

        let request = PutUserDefinedLogFieldsConfigRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };
        let err = from_put_user_defined_log_fields_config(&request)
            .expect_err("the configuration is required")
            .to_string();
        assert!(
            err.contains("user_defined_log_fields_configuration"),
            "{err}"
        );
    }

    #[test]
    fn from_get_log_fields_maps_the_subresource() {
        let request = GetUserDefinedLogFieldsConfigRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_get_user_defined_log_fields_config(&request).unwrap();
        assert_eq!(input.op_name, "GetUserDefinedLogFieldsConfig");
        assert_eq!(input.method, http::Method::GET);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input
                .parameters
                .get("userDefinedLogFieldsConfig")
                .map(String::as_str),
            Some("")
        );
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_delete_log_fields_maps_the_subresource() {
        let request = DeleteUserDefinedLogFieldsConfigRequest {
            bucket: Some("bucket".to_string()),
            ..Default::default()
        };

        let input = from_delete_user_defined_log_fields_config(&request).unwrap();
        assert_eq!(input.op_name, "DeleteUserDefinedLogFieldsConfig");
        assert_eq!(input.method, http::Method::DELETE);
        assert_eq!(input.bucket.as_deref(), Some("bucket"));
        assert_eq!(
            input
                .parameters
                .get("userDefinedLogFieldsConfig")
                .map(String::as_str),
            Some("")
        );
        assert!(input.body.is_none());
        assert_eq!(input.headers.get("Content-MD5"), Some(EMPTY_CONTENT_MD5));
    }

    #[test]
    fn from_log_fields_requires_bucket() {
        let err = from_get_user_defined_log_fields_config(
            &GetUserDefinedLogFieldsConfigRequest::default(),
        )
        .expect_err("bucket is required")
        .to_string();
        assert!(err.contains("bucket"), "{err}");

        let err = from_delete_user_defined_log_fields_config(
            &DeleteUserDefinedLogFieldsConfigRequest::default(),
        )
        .expect_err("bucket is required")
        .to_string();
        assert!(err.contains("bucket"), "{err}");
    }

    #[test]
    fn to_put_log_fields_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_put_user_defined_log_fields_config(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_delete_log_fields_keeps_the_response_only() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_delete_user_defined_log_fields_config(output).unwrap();
        assert_eq!(result.status(), 200);
        assert_eq!(result.headers().get("x-oss-request-id"), Some("id-1234"));
    }

    #[test]
    fn to_get_log_fields_parses_both_sets() {
        let output = output_with_body(concat!(
            "<UserDefinedLogFieldsConfiguration>",
            "<HeaderSet><header>header1</header><header>header2</header></HeaderSet>",
            "<ParamSet><parameter>param1</parameter></ParamSet>",
            "</UserDefinedLogFieldsConfiguration>"
        ));

        let result = to_get_user_defined_log_fields_config(output).unwrap();
        let configuration = result
            .user_defined_log_fields_configuration
            .as_ref()
            .expect("a configuration body");
        assert_eq!(
            configuration
                .header_set
                .as_ref()
                .expect("the header set")
                .headers,
            vec!["header1".to_string(), "header2".to_string()]
        );
        assert_eq!(
            configuration
                .param_set
                .as_ref()
                .expect("the parameter set")
                .parameters,
            vec!["param1".to_string()]
        );
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_log_fields_reads_a_missing_set_as_none() {
        let output = output_with_body(concat!(
            "<UserDefinedLogFieldsConfiguration>",
            "<HeaderSet><header>header1</header></HeaderSet>",
            "</UserDefinedLogFieldsConfiguration>"
        ));

        let result = to_get_user_defined_log_fields_config(output).unwrap();
        let configuration = result
            .user_defined_log_fields_configuration
            .as_ref()
            .expect("a configuration body");
        assert_eq!(
            configuration
                .header_set
                .as_ref()
                .expect("the header set")
                .headers,
            vec!["header1".to_string()]
        );
        // An absent set stays None, so the caller tells the two apart.
        assert!(configuration.param_set.is_none());
    }

    #[test]
    fn to_get_log_fields_ignores_the_extra_service_elements() {
        let output = output_with_body(concat!(
            "<UserDefinedLogFieldsConfiguration>",
            "<HeaderSet><header>header1</header><Unknown>x</Unknown></HeaderSet>",
            "<ParamSet><parameter>param1</parameter></ParamSet>",
            "</UserDefinedLogFieldsConfiguration>"
        ));

        let result = to_get_user_defined_log_fields_config(output).unwrap();
        let configuration = result
            .user_defined_log_fields_configuration
            .as_ref()
            .expect("a configuration body");
        assert_eq!(
            configuration
                .header_set
                .as_ref()
                .expect("the header set")
                .headers,
            vec!["header1".to_string()]
        );
        assert_eq!(
            configuration
                .param_set
                .as_ref()
                .expect("the parameter set")
                .parameters,
            vec!["param1".to_string()]
        );
    }

    #[test]
    fn to_get_log_fields_empty_body() {
        let output = output_with_headers([("x-oss-request-id", "id-1234")]);

        let result = to_get_user_defined_log_fields_config(output).unwrap();
        assert!(result.user_defined_log_fields_configuration.is_none());
        assert_eq!(result.status(), 200);
    }

    #[test]
    fn to_get_log_fields_rejects_malformed_xml() {
        to_get_user_defined_log_fields_config(output_with_body("<UserDefinedLogFieldsConfig"))
            .expect_err("malformed body");
    }
}
