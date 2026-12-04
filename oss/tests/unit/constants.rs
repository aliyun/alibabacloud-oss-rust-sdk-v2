// Integration tests for constants and defaults

use alibabacloud_oss_sdk_rust_v2::{
    UrlStyle, HEADER_OSS_PREFIX, HEADER_OSS_REQUEST_ID, HTTP_HEADER_CONTENT_TYPE,
};

#[test]
fn test_header_oss_prefix() {
    assert_eq!(HEADER_OSS_PREFIX.to_lowercase(), "x-oss-");
}

#[test]
fn test_http_header_content_type() {
    assert_eq!(HTTP_HEADER_CONTENT_TYPE.to_lowercase(), "content-type");
}

#[test]
fn test_header_oss_request_id() {
    assert_eq!(HEADER_OSS_REQUEST_ID.to_lowercase(), "x-oss-request-id");
}

#[test]
fn test_url_style_as_str() {
    assert_eq!(UrlStyle::VirtualHosted.as_str(), "virtual-hosted-style");
    assert_eq!(UrlStyle::Path.as_str(), "path-style");
    assert_eq!(UrlStyle::CName.as_str(), "cname-style");
}

#[test]
fn test_url_style_default() {
    assert_eq!(UrlStyle::default(), UrlStyle::VirtualHosted);
}

#[test]
fn test_url_style_values_different() {
    assert_ne!(UrlStyle::VirtualHosted, UrlStyle::Path);
    assert_ne!(UrlStyle::Path, UrlStyle::CName);
    assert_ne!(UrlStyle::VirtualHosted, UrlStyle::CName);
}

#[test]
fn test_header_prefix_format() {
    // OSS headers should start with the prefix
    assert!(HEADER_OSS_PREFIX.ends_with('-'));
}
