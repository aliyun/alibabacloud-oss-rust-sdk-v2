use base64::{self, Engine};
use bytes::Bytes;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;

use super::MeasuredClockOffset;
use crate::transport::{ResponseBody, ResponseMessage};
use crate::{Headers, ResponseHandler, ServiceError, sync_response_handler};

/// Converts an error response into a `ServiceError` whose `fields` hold the
/// first-level child elements of the XML `Error` body, falling back to the
/// base64-encoded `x-oss-err` header when the body is empty.
///
/// Successful responses pass through untouched.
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

/// The message that marks a 400 response as a signing-date clock skew error.
const CLOCK_SKEW_SIGN_DATE_MESSAGE: &str = "Invalid signing date in Authorization header.";

/// A 400 signing-date error is a clock skew only when the skew is at least this
/// many seconds.
const CLOCK_SKEW_MIN_OFFSET: i64 = 900;

/// Measures the signing clock offset of a clock skew error, stores it and states
/// that a new attempt can succeed. Returns the offset, or `None` when the error
/// is not a clock skew error or carries no usable server time.
pub(crate) fn correct_clock_skew(
    error: &mut (dyn std::error::Error + Send + Sync + 'static),
    stored: &MeasuredClockOffset,
) -> Option<i64> {
    let service_error = error.downcast_mut::<ServiceError>()?;

    let code = service_error.error_code();
    let is_skew_error = match service_error.status_code() {
        403 => code == "RequestTimeTooSkewed",
        400 => {
            code == "InvalidArgument"
                && service_error.error_message() == CLOCK_SKEW_SIGN_DATE_MESSAGE
        }
        _ => false,
    };
    if !is_skew_error {
        return None;
    }

    let server_time = service_error
        .timestamp()
        .or_else(|| parse_utc_time(service_error.field("ServerTime")?))?;
    let offset = server_time.timestamp() - Utc::now().timestamp();

    if service_error.status_code() == 400 && offset.abs() < CLOCK_SKEW_MIN_OFFSET {
        return None;
    }

    stored.set(offset);
    service_error.retryable = Some(true);

    Some(offset)
}

/// The response handler that turns an error response into a `ServiceError`, and
/// corrects a clock skew into `clock_offset` when one is given.
pub(crate) fn service_error_handler(
    clock_offset: Option<Arc<MeasuredClockOffset>>,
) -> ResponseHandler {
    sync_response_handler(move |response| {
        let result = try_convert_service_error(response);
        result.map_err(|mut err| {
            if let Some(stored) = &clock_offset {
                correct_clock_skew(err.as_mut(), stored);
            }
            err
        })
    })
}

/// Parses the ISO 8601 UTC time the service reports in `ServerTime`.
fn parse_utc_time(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(DateTime::<Utc>::from)
}

#[cfg(test)]
mod tests {
    use bytes::Bytes;
    use chrono::Duration as ChronoDuration;
    use http::{HeaderMap, HeaderValue, StatusCode};

    use super::*;
    use crate::RetryableError;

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

    /// Builds a response whose `Date` header is `offset` seconds away from the
    /// local time; `offset` 0 removes the header.
    fn skewed_response(status: StatusCode, body: &str, offset: i64) -> ResponseMessage {
        let mut response = error_response(status, body);
        if offset == 0 {
            response.headers.remove("date");
        } else {
            let server_time = Utc::now() + ChronoDuration::seconds(offset);
            response.headers.insert(
                "date",
                HeaderValue::from_str(&crate::utils::format_http_date(&server_time)).unwrap(),
            );
        }
        response
    }

    /// Builds a service error from a skewed response.
    fn skew_error(
        status: StatusCode,
        body: &str,
        offset: i64,
    ) -> Box<dyn std::error::Error + Send + Sync> {
        try_convert_service_error(&skewed_response(status, body, offset)).unwrap_err()
    }

    /// The handler given a slot corrects the skew into it and states the
    /// retryability on the error.
    #[tokio::test]
    async fn test_service_error_handler_corrects_a_clock_skew() {
        let stored = Arc::new(MeasuredClockOffset::new());
        let handler = service_error_handler(Some(stored.clone()));
        let mut response = skewed_response(
            StatusCode::FORBIDDEN,
            "<Error><Code>RequestTimeTooSkewed</Code></Error>",
            3600,
        );

        let err = handler(&mut response).await.unwrap_err();

        assert!((stored.get().unwrap() - 3600).abs() <= 1);
        assert_eq!(
            err.downcast_ref::<ServiceError>().unwrap().retryability(),
            Some(true)
        );
    }

    /// Without a slot the handler only converts the error, and a successful
    /// response passes through.
    #[tokio::test]
    async fn test_service_error_handler_without_a_slot() {
        let handler = service_error_handler(None);
        let mut response = skewed_response(
            StatusCode::FORBIDDEN,
            "<Error><Code>RequestTimeTooSkewed</Code></Error>",
            3600,
        );

        let err = handler(&mut response).await.unwrap_err();
        let service_error = err.downcast_ref::<ServiceError>().unwrap();
        assert_eq!(service_error.error_code(), "RequestTimeTooSkewed");
        assert_eq!(service_error.retryability(), None);

        let mut response = error_response(StatusCode::OK, "");
        assert!(handler(&mut response).await.is_ok());
    }

    #[test]
    fn test_correct_clock_skew_of_too_skewed_request() {
        let stored = MeasuredClockOffset::new();
        let body = "<Error><Code>RequestTimeTooSkewed</Code></Error>";
        let mut err = skew_error(StatusCode::FORBIDDEN, body, 3600);

        let offset = correct_clock_skew(err.as_mut(), &stored).unwrap();
        // The server time is one hour ahead of the local time.
        assert!((offset - 3600).abs() <= 1);
        assert!((stored.get().unwrap() - 3600).abs() <= 1);
        assert_eq!(
            err.downcast_ref::<ServiceError>().unwrap().retryability(),
            Some(true)
        );
    }

    #[test]
    fn test_correct_clock_skew_reads_the_server_time_element() {
        let stored = MeasuredClockOffset::new();
        // Without a Date header the ServerTime element carries the server time.
        let server_time = (Utc::now() + ChronoDuration::seconds(7200))
            .format("%Y-%m-%dT%H:%M:%S.000Z")
            .to_string();
        let body = format!(
            "<Error><Code>RequestTimeTooSkewed</Code><ServerTime>{server_time}</ServerTime></Error>"
        );
        let mut err = skew_error(StatusCode::FORBIDDEN, &body, 0);

        let offset = correct_clock_skew(err.as_mut(), &stored).unwrap();
        assert!((offset - 7200).abs() <= 1);
    }

    #[test]
    fn test_correct_clock_skew_of_sign_date_error() {
        let stored = MeasuredClockOffset::new();
        let body = format!(
            "<Error><Code>InvalidArgument</Code><Message>{CLOCK_SKEW_SIGN_DATE_MESSAGE}</Message></Error>"
        );

        // A skew inside the accepted signing window is not corrected.
        let mut err = skew_error(StatusCode::BAD_REQUEST, &body, 300);
        assert!(correct_clock_skew(err.as_mut(), &stored).is_none());
        assert_eq!(stored.get(), None);

        // A skew outside it is.
        let mut err = skew_error(StatusCode::BAD_REQUEST, &body, 1000);
        let offset = correct_clock_skew(err.as_mut(), &stored).unwrap();
        assert!((offset - 1000).abs() <= 1);

        // A 403 is corrected whatever the size of the skew.
        let mut err = skew_error(
            StatusCode::FORBIDDEN,
            "<Error><Code>RequestTimeTooSkewed</Code></Error>",
            300,
        );
        assert!(correct_clock_skew(err.as_mut(), &stored).is_some());
    }

    #[test]
    fn test_correct_clock_skew_ignores_other_errors() {
        let stored = MeasuredClockOffset::new();

        // A service error that is not about the clock.
        let mut err = skew_error(
            StatusCode::FORBIDDEN,
            "<Error><Code>AccessDenied</Code></Error>",
            3600,
        );
        assert!(correct_clock_skew(err.as_mut(), &stored).is_none());

        // The wrong code for a 400 response.
        let mut err = skew_error(
            StatusCode::BAD_REQUEST,
            "<Error><Code>InvalidArgument</Code><Message>invalid</Message></Error>",
            3600,
        );
        assert!(correct_clock_skew(err.as_mut(), &stored).is_none());

        // A clock skew error without any server time.
        let mut err = skew_error(
            StatusCode::FORBIDDEN,
            "<Error><Code>RequestTimeTooSkewed</Code></Error>",
            0,
        );
        assert!(correct_clock_skew(err.as_mut(), &stored).is_none());
        assert_eq!(
            err.downcast_ref::<ServiceError>().unwrap().retryability(),
            None
        );

        // An error that is not a service error.
        let mut io_error = std::io::Error::other("connection reset");
        assert!(correct_clock_skew(&mut io_error, &stored).is_none());
        assert_eq!(stored.get(), None);
    }
}
