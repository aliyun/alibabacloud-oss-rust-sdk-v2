use std::time::SystemTime;

use base64::{self, Engine};
use chrono::DateTime;

use crate::transport::{ResponseBody, ResponseMessage};
use crate::{Headers, ServiceError};

/// Converts an error response into a `ServiceError` by parsing the response
/// body (XML), falling back to the base64-encoded `x-oss-err` header when the
/// body is empty.
///
/// Successful responses pass through untouched. This function is registered
/// as the first response handler in the execute context.
pub(crate) fn try_convert_service_error(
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
        if let Some(encoded_err) = response.header("x-oss-err") {
            if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded_err) {
                snapshot = decoded;
            }
        }
    }

    let headers = Headers::from_header_map(&response.headers);

    let mut service_error = ServiceError {
        status_code: i32::from(response.status.as_u16()),
        code: "BadErrorResponse".to_string(),
        request_id: response
            .header("x-oss-request-id")
            .unwrap_or_default()
            .to_string(),
        timestamp: Some(timestamp),
        request_target: response.request_target.clone(),
        snapshot: snapshot.clone(),
        headers,
        message: String::new(),
        ec: String::new(),
    };

    if snapshot.is_empty() {
        // An empty body (even after the x-oss-err fallback) is a
        // BadErrorResponse with message "Empty body".
        service_error.message = "Empty body".to_string();
    } else {
        let content = String::from_utf8_lossy(&snapshot);
        match root_element_name(&content) {
            Some(name) if name.starts_with(b"Error") => {
                match quick_xml::de::from_str::<ServiceError>(&content) {
                    Ok(parsed) => {
                        service_error.code = parsed.code;
                        service_error.message = parsed.message;
                        service_error.request_id = parsed.request_id;
                        service_error.ec = parsed.ec;
                    }
                    Err(err) => {
                        service_error.code = "ParseXMLError".to_string();
                        service_error.message = err.to_string();
                    }
                }
            }
            Some(_) => {
                // The root node name must be Error.
                service_error.code = "ParseXMLError".to_string();
                let len = snapshot.len().min(255);
                service_error.message = format!(
                    "Xml format invalid, root node name is not Error. the content is:\n{}",
                    String::from_utf8_lossy(&snapshot[..len])
                );
            }
            None => {
                // No root element at all: malformed XML.
                service_error.code = "ParseXMLError".to_string();
                service_error.message = quick_xml::de::from_str::<ServiceError>(&content)
                    .map(|_| String::new())
                    .unwrap_or_else(|err| err.to_string());
            }
        }
    }
    Err(service_error.into())
}

/// Returns the first root element name, skipping declarations, comments and
/// processing instructions.
fn root_element_name(content: &str) -> Option<Vec<u8>> {
    use quick_xml::events::Event;
    let mut reader = quick_xml::Reader::from_str(content);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                return Some(e.name().as_ref().to_vec());
            }
            Ok(Event::Eof) | Err(_) => return None,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use bytes::Bytes;
    use http::{HeaderMap, HeaderValue, StatusCode};

    use super::*;

    fn error_response(status: StatusCode, body: &str) -> ResponseMessage {
        let mut headers = HeaderMap::new();
        headers.insert("x-oss-request-id", HeaderValue::from_static("req-123"));
        headers.insert(
            "date",
            HeaderValue::from_static("Wed, 28 Dec 2022 10:27:41 GMT"),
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
        assert_eq!(service_error.status_code, 404);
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
        assert_eq!(service_error.code, "ParseXMLError");
        assert!(!service_error.message.is_empty());
        // Request id falls back to the response header.
        assert_eq!(service_error.request_id, "req-123");
    }

    #[test]
    fn test_parse_empty_body() {
        let response = error_response(StatusCode::NOT_FOUND, "");
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.code, "BadErrorResponse");
        assert_eq!(service_error.message, "Empty body");
        assert_eq!(service_error.request_id, "req-123");
        assert!(service_error.ec.is_empty());
        assert!(service_error.snapshot.is_empty());
    }

    #[test]
    fn test_parse_not_error_root() {
        let body = "<NotError><Code>NoSuchBucket</Code></NotError>";
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.code, "ParseXMLError");
        assert!(service_error
            .message
            .starts_with("Xml format invalid, root node name is not Error. the content is:\n"));
        assert_eq!(service_error.request_id, "req-123");
    }

    #[test]
    fn test_parse_complex_error_ignores_inner_error() {
        let body = r#"<Error>
            <Code>NoSuchBucket</Code>
            <Message>The specified bucket does not exist.</Message>
            <RequestId>rid-1</RequestId>
            <InnerError><Field1>v1</Field1></InnerError>
            <EC>0015-00000101</EC>
        </Error>"#;
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.code, "NoSuchBucket");
        assert_eq!(service_error.request_id, "rid-1");
        assert_eq!(service_error.ec, "0015-00000101");
    }

    #[test]
    fn test_parse_base64_err_header() {
        let body = r#"<Error><Code>AccessDenied</Code><Message>denied</Message><RequestId>rid</RequestId><EC></EC></Error>"#;
        let encoded = base64::engine::general_purpose::STANDARD.encode(body);
        let mut response = error_response(StatusCode::FORBIDDEN, "");
        response
            .headers
            .insert("x-oss-err", HeaderValue::from_str(&encoded).unwrap());

        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.code, "AccessDenied");
        assert_eq!(service_error.message, "denied");
    }
}
