use base64::{self, Engine};
use bytes::Bytes;
use std::collections::HashMap;

use crate::transport::{ResponseBody, ResponseMessage};
use crate::{Headers, ServiceError};

/// Converts an error response into a `ServiceError` whose `fields` hold the
/// first-level child elements of the XML `Error` body, falling back to the
/// base64-encoded `x-oss-err` header when the body is empty.
///
/// Successful responses pass through untouched. This function is registered
/// as the first response handler in the execute context.
pub(crate) fn try_convert_service_error(
    response: &ResponseMessage,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if response.is_success() {
        return Ok(());
    }

    let mut snapshot: Bytes = match &response.body {
        ResponseBody::Buffered(bytes) => bytes.clone(),
        ResponseBody::Stream(_) => Bytes::new(),
    };

    if snapshot.is_empty() {
        if let Some(encoded_err) = response.header("x-oss-err") {
            if let Ok(decoded) = base64::engine::general_purpose::STANDARD.decode(encoded_err) {
                snapshot = Bytes::from(decoded);
            }
        }
    }

    let headers = Headers::from_header_map(&response.headers);
    let fields = error_fields(&snapshot);

    let service_error = ServiceError::new(
        i32::from(response.status.as_u16()),
        response.request_target.clone(),
        fields,
        headers,
        snapshot,
    );

    Err(service_error.into())
}

/// Collects the first-level child elements of the `Error` body into a map. An
/// empty body, a body that is not XML, and a root other than `Error` each get
/// their own `Code` and `Message` entries.
fn error_fields(snapshot: &[u8]) -> HashMap<String, String> {
    if snapshot.is_empty() {
        // An empty body (even after the x-oss-err fallback) is a
        // BadErrorResponse with message "Empty body".
        return invalid_fields("BadErrorResponse", "Empty body".to_string());
    }

    let content = String::from_utf8_lossy(snapshot);
    match root_element_name(&content) {
        Some(name) if name.starts_with(b"Error") => match first_level_fields(&content) {
            Ok(fields) => fields,
            Err(err) => invalid_fields("ParseXMLError", err),
        },
        Some(_) => {
            // The root node name must be Error.
            invalid_fields(
                "ParseXMLError",
                format!(
                    "Xml format invalid, root node name is not Error. the content is:\n{}",
                    snippet(snapshot)
                ),
            )
        }
        None => invalid_fields(
            "ParseXMLError",
            format!(
                "Xml format invalid, no root element. the content is:\n{}",
                snippet(snapshot)
            ),
        ),
    }
}

fn invalid_fields(code: &str, message: String) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    fields.insert("Code".to_string(), code.to_string());
    fields.insert("Message".to_string(), message);
    fields
}

/// Returns at most the first 255 bytes of the body, for use in an error message.
fn snippet(snapshot: &[u8]) -> String {
    String::from_utf8_lossy(&snapshot[..snapshot.len().min(255)]).into_owned()
}

/// Reads the direct child elements of the root node. A nested element, and an
/// element whose text is empty, is not recorded; the first of two elements that
/// share a name wins.
fn first_level_fields(content: &str) -> Result<HashMap<String, String>, String> {
    use quick_xml::events::Event;

    let mut reader = quick_xml::Reader::from_str(content);
    let mut fields = HashMap::new();
    // Depth 1 is the root node, depth 2 holds the error fields.
    let mut depth = 0usize;
    let mut name: Option<String> = None;
    let mut text = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                depth += 1;
                if depth == 2 {
                    name = Some(String::from_utf8_lossy(e.name().as_ref()).into_owned());
                    text.clear();
                }
            }
            Ok(Event::Text(t)) if depth == 2 && name.is_some() => {
                if let Ok(value) = t.decode() {
                    text.push_str(&value);
                }
            }
            Ok(Event::CData(t)) if depth == 2 && name.is_some() => {
                if let Ok(value) = t.decode() {
                    text.push_str(&value);
                }
            }
            Ok(Event::End(_)) => {
                if depth == 2 {
                    if let Some(field) = name.take() {
                        let value = text.trim();
                        if !value.is_empty() && !fields.contains_key(&field) {
                            fields.insert(field, value.to_string());
                        }
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(err.to_string()),
            _ => {}
        }
    }

    // An unclosed node means the document was truncated.
    if depth != 0 {
        return Err("unexpected end of xml document".to_string());
    }

    Ok(fields)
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
        assert_eq!(service_error.status_code(), 404);
        assert_eq!(service_error.error_code(), "NoSuchKey");
        assert_eq!(
            service_error.error_message(),
            "The specified key does not exist."
        );
        assert_eq!(service_error.request_id(), "6499D7FE3520D334339F8907");
        assert_eq!(service_error.ec(), "0026-00000001");
        assert!(service_error.timestamp().is_some());
        assert_eq!(
            service_error.request_target(),
            "GET https://bucket.oss-cn-hangzhou.aliyuncs.com/key"
        );
        // The typed fields are copies of the parsed body.
        assert_eq!(service_error.field("Code"), Some("NoSuchKey"));
        assert_eq!(
            service_error.field("Message"),
            Some("The specified key does not exist.")
        );
        assert_eq!(service_error.fields().len(), 4);
    }

    #[test]
    fn test_parse_invalid_xml_body() {
        let response = error_response(StatusCode::BAD_REQUEST, "not xml");
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.error_code(), "ParseXMLError");
        assert!(
            service_error
                .error_message()
                .starts_with("Xml format invalid, no root element. the content is:\n")
        );
        // Request id falls back to the response header.
        assert_eq!(service_error.request_id(), "req-123");
        assert_eq!(service_error.field("Code"), Some("ParseXMLError"));
    }

    #[test]
    fn test_parse_empty_body() {
        let response = error_response(StatusCode::NOT_FOUND, "");
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.error_code(), "BadErrorResponse");
        assert_eq!(service_error.error_message(), "Empty body");
        assert_eq!(service_error.request_id(), "req-123");
        assert!(service_error.ec().is_empty());
        assert!(service_error.snapshot().is_empty());
        // The fallback fields are part of the map as well.
        assert_eq!(service_error.field("Code"), Some("BadErrorResponse"));
        assert_eq!(service_error.field("Message"), Some("Empty body"));
        assert_eq!(service_error.fields().len(), 2);
    }

    #[test]
    fn test_parse_not_error_root() {
        let body = "<NotError><Code>NoSuchBucket</Code></NotError>";
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.error_code(), "ParseXMLError");
        assert!(
            service_error
                .error_message()
                .starts_with("Xml format invalid, root node name is not Error. the content is:\n")
        );
        assert_eq!(service_error.request_id(), "req-123");
        assert_eq!(service_error.field("Code"), Some("ParseXMLError"));
        // The wrong root's children are not error fields.
        assert_eq!(service_error.field("NoSuchBucket"), None);
        assert_eq!(service_error.fields().len(), 2);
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
        assert_eq!(service_error.error_code(), "NoSuchBucket");
        assert_eq!(service_error.request_id(), "rid-1");
        assert_eq!(service_error.ec(), "0015-00000101");
        // A nested node contributes no field.
        assert_eq!(service_error.field("InnerError"), None);
        assert_eq!(service_error.field("Field1"), None);
        assert_eq!(service_error.fields().len(), 4);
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
        assert_eq!(service_error.error_code(), "AccessDenied");
        assert_eq!(service_error.error_message(), "denied");
    }

    #[test]
    fn test_timestamp_comes_from_the_date_header() {
        let body = "<Error><Code>NoSuchKey</Code></Error>";

        // The response header carries the server time.
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(
            service_error.timestamp().unwrap().to_rfc3339(),
            "2022-12-28T10:27:41+00:00"
        );

        // Without a Date header there is no time.
        let mut response = error_response(StatusCode::NOT_FOUND, body);
        response.headers.remove("date");
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert!(service_error.timestamp().is_none());
    }

    #[test]
    fn test_error_fields_skip_nested_elements() {
        let body = r#"<Error>
            <Code>AccessDenied</Code>
            <AccessDeniedDetail>
                <AuthAction>oss:GetObject</AuthAction>
                <PolicyType>ResourceGroupLevelIdentityBasedPolicy</PolicyType>
            </AccessDeniedDetail>
            <HostId>bucket.oss-cn-hangzhou.aliyuncs.com</HostId>
            <EC>0003-00000001</EC>
        </Error>"#;
        let response = error_response(StatusCode::FORBIDDEN, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();

        // Only the first level is collected: neither the nested node itself nor
        // its children get an entry.
        assert_eq!(service_error.field("AccessDeniedDetail"), None);
        assert_eq!(service_error.field("AuthAction"), None);
        assert_eq!(service_error.fields().len(), 3);
        assert_eq!(
            service_error.field("HostId"),
            Some("bucket.oss-cn-hangzhou.aliyuncs.com")
        );
        assert_eq!(service_error.field("EC"), Some("0003-00000001"));
    }

    #[test]
    fn test_error_fields_expose_server_time() {
        let body = r#"<Error>
            <Code>RequestTimeTooSkewed</Code>
            <Message>The difference between the request time and the current time is too large.</Message>
            <MaxAllowedTime>2023-01-01T00:00:00.000Z</MaxAllowedTime>
            <ServerTime>2023-01-01T08:00:00.000Z</ServerTime>
        </Error>"#;
        let response = error_response(StatusCode::FORBIDDEN, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.error_code(), "RequestTimeTooSkewed");
        assert_eq!(
            service_error.field("ServerTime"),
            Some("2023-01-01T08:00:00.000Z")
        );
        assert_eq!(
            service_error.field("MaxAllowedTime"),
            Some("2023-01-01T00:00:00.000Z")
        );
    }

    #[test]
    fn test_error_fields_handle_cdata_and_duplicates() {
        let body = r#"<Error><Code>NoSuchBucket</Code><Message><![CDATA[not found]]></Message><Code>Other</Code><EC></EC></Error>"#;
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        // The first of two elements with the same name wins.
        assert_eq!(service_error.field("Code"), Some("NoSuchBucket"));
        assert_eq!(service_error.field("Message"), Some("not found"));
        // An element without text is not recorded.
        assert_eq!(service_error.field("EC"), None);
        assert_eq!(service_error.ec(), "");
    }

    #[test]
    fn test_error_fields_of_broken_document() {
        // An unclosed root node is a ParseXMLError.
        let body = "<Error><Code>NoSuchKey</Code>";
        let response = error_response(StatusCode::NOT_FOUND, body);
        let err = try_convert_service_error(&response).unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.error_code(), "ParseXMLError");
        assert!(!service_error.error_message().is_empty());
        assert_eq!(service_error.request_id(), "req-123");
    }
}
