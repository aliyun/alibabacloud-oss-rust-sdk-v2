use std::time::SystemTime;

use base64::{self, Engine};
use chrono::DateTime;

use crate::transport::{ResponseBody, ResponseMessage};
use crate::{ServiceError, HEADER_OSS_ERR, HEADER_OSS_REQUEST_ID};

/// Converts an error response into a `ServiceError` by parsing the response
/// body (XML), falling back to the base64-encoded `x-oss-err` header when the
/// body is empty.
///
/// Successful responses pass through untouched. This function is registered
/// as the first response handler in the execute context.
pub fn try_convert_service_error(
    response: &ResponseMessage,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if response.is_success() {
        return Ok(());
    }

    let timestamp: SystemTime = response
        .header("Date")
        .and_then(|v| DateTime::parse_from_rfc2822(v).ok())
        .map(|datetime| datetime.into())
        .unwrap_or_else(SystemTime::now);

    let mut snapshot: Vec<u8> = match &response.body {
        ResponseBody::Buffered(bytes) => bytes.to_vec(),
        ResponseBody::Stream(_) => Vec::new(),
    };

    if snapshot.is_empty() {
        if let Some(encoded_err) = response.header(HEADER_OSS_ERR) {
            if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded_err) {
                snapshot = decoded;
            }
        }
    }

    let mut headers = http::HeaderMap::new();
    for (key, value) in &response.headers {
        if let (Ok(name), Ok(val)) = (
            http::HeaderName::from_bytes(key.as_bytes()),
            http::HeaderValue::from_str(value),
        ) {
            headers.insert(name, val);
        }
    }

    let mut service_error = ServiceError {
        status_code: response.status,
        code: "BadErrorResponse".to_string(),
        request_id: response
            .header(HEADER_OSS_REQUEST_ID)
            .unwrap_or_default()
            .to_string(),
        timestamp: Some(timestamp),
        request_target: response.request_target.clone(),
        snapshot: snapshot.clone(),
        headers,
        message: String::new(),
        ec: String::new(),
    };

    match quick_xml::de::from_str::<ServiceError>(&String::from_utf8_lossy(&snapshot)) {
        Ok(parsed) => {
            service_error.code = parsed.code;
            service_error.message = parsed.message;
            service_error.request_id = parsed.request_id;
            service_error.ec = parsed.ec;
        }
        Err(err) => {
            let len = snapshot.len().min(256);
            service_error.message = format!(
                "Failed to parse xml from response body due to: {}. With part response body {}.",
                err,
                String::from_utf8_lossy(&snapshot[..len])
            );
        }
    }
    Err(service_error.into())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use bytes::Bytes;
    use http::StatusCode;

    use super::*;

    fn error_response(status: StatusCode, body: &str) -> ResponseMessage {
        let mut headers = HashMap::new();
        headers.insert("x-oss-request-id".to_string(), "req-123".to_string());
        headers.insert(
            "date".to_string(),
            "Wed, 28 Dec 2022 10:27:41 GMT".to_string(),
        );
        ResponseMessage {
            status,
            headers,
            body: ResponseBody::Buffered(Bytes::from(body.to_string())),
            request_target: "GET https://bucket.oss-cn-hangzhou.aliyuncs.com/key".to_string(),
        }
    }

    #[test]
    fn test_success_response_passes_through() {
        let response = error_response(StatusCode::OK, "");
        assert!(try_convert_service_error(&response).is_ok());
    }

    #[test]
    fn test_parse_xml_error_body() {
        let body = r#"<?xml version="1.0" encoding="UTF-8"?>
<Error>
  <Code>NoSuchKey</Code>
  <Message>The specified key does not exist.</Message>
  <RequestId>6499D7FE3520D334339F8907</RequestId>
  <EC>0026-00000001</EC>
</Error>"#;
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.status_code, StatusCode::NOT_FOUND);
        assert_eq!(service_error.code, "NoSuchKey");
        assert_eq!(service_error.message, "The specified key does not exist.");
        assert_eq!(service_error.request_id, "6499D7FE3520D334339F8907");
        assert_eq!(service_error.ec, "0026-00000001");
        assert!(service_error.timestamp.is_some());
        assert_eq!(
            service_error.request_target,
            "GET https://bucket.oss-cn-hangzhou.aliyuncs.com/key"
        );
    }

    #[test]
    fn test_parse_invalid_xml_body() {
        let response = error_response(StatusCode::BAD_REQUEST, "not xml");
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.code, "BadErrorResponse");
        assert!(service_error.message.starts_with("Failed to parse xml"));
        // Request id falls back to the response header.
        assert_eq!(service_error.request_id, "req-123");
    }

    #[test]
    fn test_parse_base64_err_header() {
        let body = r#"<Error><Code>AccessDenied</Code><Message>denied</Message><RequestId>rid</RequestId><EC></EC></Error>"#;
        let encoded = base64::engine::general_purpose::STANDARD.encode(body);
        let mut response = error_response(StatusCode::FORBIDDEN, "");
        response.headers.insert("x-oss-err".to_string(), encoded);

        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.code, "AccessDenied");
        assert_eq!(service_error.message, "denied");
    }
}
