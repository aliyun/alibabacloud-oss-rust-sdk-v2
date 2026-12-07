use std::sync::OnceLock;

use regex::Regex;

/// Represents the type of endpoint for accessing OSS.
#[derive(Debug, PartialEq, Eq)]
pub enum EndpointKind {
    /// Access OSS over the public network, oss-\[region\].aliyuncs.com
    Public,
    /// Access OSS over the internal network,
    /// oss-\[region\]-internal.aliyuncs.com
    Internal,
    /// Access OSS over the global acceleration endpoint,
    /// oss-accelerate.aliyuncs.com
    Accelerate,
    /// Access OSS over the acceleration endpoint outside the Chinese mainland,
    /// oss-accelerate-overseas.aliyuncs.com
    #[allow(unused)]
    AccelerateOverseas,
    /// Access OSS over the dual stack endpoint that support both IPv4 and IPv6,
    /// \[region\].oss.aliyuncs.com
    DualStack,
}

fn scheme_pattern() -> &'static Regex {
    static SCHEME_PATTERN: OnceLock<Regex> = OnceLock::new();
    SCHEME_PATTERN.get_or_init(|| Regex::new(r"^([^:]+)://").expect("Invalid regex pattern"))
}

/// Adds the scheme (http or https) to the endpoint if it doesn't already have
/// one.
///
/// # Arguments
///
/// * `endpoint` - The endpoint URL.
/// * `disable_ssl` - A flag indicating whether SSL is disabled.
///
/// # Returns
///
/// The endpoint URL with the scheme added.
pub(crate) fn add_endpoint_scheme(endpoint: &str, disable_ssl: bool) -> String {
    if !endpoint.is_empty() && !scheme_pattern().is_match(endpoint) {
        let scheme = if disable_ssl { "http" } else { "https" };
        format!("{}://{}", scheme, endpoint)
    } else {
        endpoint.to_string()
    }
}

/// Generates the endpoint URL based on the region, SSL settings, and endpoint
/// type.
///
/// # Arguments
///
/// * `region` - The region where the OSS is located.
/// * `disable_ssl` - A flag indicating whether SSL is disabled.
/// * `endpoint_type` - The type of endpoint to generate.
///
/// # Returns
///
/// The generated endpoint URL.
pub(crate) fn endpoint_from_region(
    region: &str,
    disable_ssl: bool,
    endpoint_type: EndpointKind,
) -> String {
    let scheme = if disable_ssl { "http" } else { "https" };
    let endpoint = match endpoint_type {
        EndpointKind::Internal => format!("oss-{}-internal.aliyuncs.com", region),
        EndpointKind::DualStack => format!("{}.oss.aliyuncs.com", region),
        EndpointKind::Accelerate => "oss-accelerate.aliyuncs.com".to_string(),
        EndpointKind::AccelerateOverseas => "oss-accelerate-overseas.aliyuncs.com".to_string(),
        _ => format!("oss-{}.aliyuncs.com", region),
    };
    format!("{}://{}", scheme, endpoint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_endpoint_scheme() {
        assert_eq!("", add_endpoint_scheme("", true));
        assert_eq!("", add_endpoint_scheme("", false));
        assert_eq!("https://123", add_endpoint_scheme("123", false));
        assert_eq!("http://123", add_endpoint_scheme("123", true));
        assert_eq!("http://123", add_endpoint_scheme("http://123", false));
        assert_eq!("ftp://123", add_endpoint_scheme("ftp://123", false));
    }

    #[test]
    fn test_endpoint_from_region() {
        // EndpointPublic
        assert_eq!(
            "https://oss-.aliyuncs.com",
            endpoint_from_region("", false, EndpointKind::Public)
        );
        assert_eq!(
            "http://oss-.aliyuncs.com",
            endpoint_from_region("", true, EndpointKind::Public)
        );
        assert_eq!(
            "https://oss-cn-hangzhou.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", false, EndpointKind::Public)
        );
        assert_eq!(
            "http://oss-cn-hangzhou.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", true, EndpointKind::Public)
        );

        // EndpointInternal
        assert_eq!(
            "https://oss--internal.aliyuncs.com",
            endpoint_from_region("", false, EndpointKind::Internal)
        );
        assert_eq!(
            "http://oss--internal.aliyuncs.com",
            endpoint_from_region("", true, EndpointKind::Internal)
        );
        assert_eq!(
            "https://oss-cn-hangzhou-internal.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", false, EndpointKind::Internal)
        );
        assert_eq!(
            "http://oss-cn-hangzhou-internal.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", true, EndpointKind::Internal)
        );

        // EndpointAccelerate
        assert_eq!(
            "https://oss-accelerate.aliyuncs.com",
            endpoint_from_region("", false, EndpointKind::Accelerate)
        );
        assert_eq!(
            "http://oss-accelerate.aliyuncs.com",
            endpoint_from_region("", true, EndpointKind::Accelerate)
        );
        assert_eq!(
            "https://oss-accelerate.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", false, EndpointKind::Accelerate)
        );
        assert_eq!(
            "http://oss-accelerate.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", true, EndpointKind::Accelerate)
        );

        // EndpointAccelerateOverseas
        assert_eq!(
            "https://oss-accelerate-overseas.aliyuncs.com",
            endpoint_from_region("", false, EndpointKind::AccelerateOverseas)
        );
        assert_eq!(
            "http://oss-accelerate-overseas.aliyuncs.com",
            endpoint_from_region("", true, EndpointKind::AccelerateOverseas)
        );
        assert_eq!(
            "https://oss-accelerate-overseas.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", false, EndpointKind::AccelerateOverseas)
        );
        assert_eq!(
            "http://oss-accelerate-overseas.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", true, EndpointKind::AccelerateOverseas)
        );

        // EndpointDualStack
        assert_eq!(
            "https://.oss.aliyuncs.com",
            endpoint_from_region("", false, EndpointKind::DualStack)
        );
        assert_eq!(
            "http://.oss.aliyuncs.com",
            endpoint_from_region("", true, EndpointKind::DualStack)
        );
        assert_eq!(
            "https://cn-hangzhou.oss.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", false, EndpointKind::DualStack)
        );
        assert_eq!(
            "http://cn-hangzhou.oss.aliyuncs.com",
            endpoint_from_region("cn-hangzhou", true, EndpointKind::DualStack)
        );
    }
}
