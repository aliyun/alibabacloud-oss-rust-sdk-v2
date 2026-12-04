use std::net::IpAddr;
use std::sync::Arc;
use std::str::FromStr;
#[allow(unused_imports)]
#[allow(unused_imports)]
use std::{io, vec};

use url::Url;

use super::{ClientInnerOptions, ClientOptions};
use crate::config::Config;
use crate::ClientError;
use crate::retry::Standard as StandardRetryer;
use crate::signer::{SignerV1, SignerV4};
use crate::transport::{self, TransportConfig};
#[allow(unused_imports)]
use crate::utils::{
    add_endpoint_scheme, endpoint_from_region, is_valid_region, EndpointKind,
    DEFAULT_USER_AGENT,
};
use crate::{FeatureFlags, SignatureVersion, UrlStyle, DEFAULT_SIGNATURE_VERSION};

/// Resolves the endpoint based on the provided configuration and updates the
/// client options. If a custom endpoint is specified, it is used. Otherwise,
/// the endpoint is determined based on the region and other configuration
/// options. The resolved endpoint is then set in the `client_options` struct.
pub fn resolve_endpoint(config: &Config, client_options: &mut ClientOptions) {
    let disable_ssl = config.disable_ssl.unwrap_or(false);
    let mut endpoint = config.endpoint.clone().unwrap_or_default();
    let region = config.region.clone().unwrap_or_default();

    if !endpoint.is_empty() {
        endpoint = add_endpoint_scheme(&endpoint, disable_ssl);
    } else if is_valid_region(&region) {
        endpoint = endpoint_from_region(
            &region,
            disable_ssl,
            if config.use_internal_endpoint.unwrap_or(false) {
                EndpointKind::Internal
            } else if config.use_dual_stack_endpoint.unwrap_or(false) {
                EndpointKind::DualStack
            } else if config.use_accelerate_endpoint.unwrap_or(false) {
                EndpointKind::Accelerate
            } else {
                EndpointKind::Public
            },
        );
    }

    if !endpoint.is_empty() {
        if let Ok(parsed_url) = Url::from_str(&endpoint) {
            client_options.endpoint = Some(parsed_url);
        }
    }
}

/// Resolves the retryer based on the provided configuration and updates the
/// client options. If a retryer is not already set in the `client_options`, a
/// default `StandardRetryer` is created and set.
pub fn resolve_retryer(_config: &Config, client_options: &mut ClientOptions) {
    if client_options.retryer.is_none() {
        client_options.retryer = Some(Arc::new(StandardRetryer::new()));
    }
}

/// Resolves the HTTP client based on the provided configuration and updates the
/// client options. If an HTTP client is not already set in the
/// `client_options`, a new HTTP client is created and set using the provided
/// transport configuration.
pub fn resolve_http_client(
    config: &Config,
    client_options: &mut ClientOptions,
    #[allow(unused)] inner_options: &mut ClientInnerOptions,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if client_options.http_client.is_some() {
        return Ok(());
    }

    let transport_config = TransportConfig {
        connect_timeout: config.connect_timeout,
        read_write_timeout: config.read_write_timeout,
        enabled_redirect: config.enabled_redirect,
        insecure_skip_verify: config.insecure_skip_verify,
        use_env_proxy: config.proxy_from_environment,
        all_proxy: match &config.proxy_host {
            Some(proxy_string) => Some(proxy_string.parse().map_err(|e| {
                ClientError::new(
                    "InvalidConfiguration",
                    &format!("invalid proxy host {}: {}", proxy_string, e),
                )
            })?),
            None => None,
        },
        ..Default::default()
    };


    client_options.http_client = Some(
        transport::new_http_client_builder(&transport_config, &[])?
            .build()
            .map_err(|e| {
                ClientError::new(
                    "InvalidConfiguration",
                    &format!("failed to create HTTP client: {}", e),
                )
            })?,
    );
    Ok(())
}

/// Resolves the signer based on the provided configuration and updates the
/// client options. If a signer is not already set in the `client_options`, a
/// signer is selected based on the configured signature version.
pub fn resolve_signer(config: &Config, client_options: &mut ClientOptions) {
    if client_options.signer.is_some() {
        return;
    }

    match if let Some(config_version) = config.signature_version {
        config_version
    } else {
        DEFAULT_SIGNATURE_VERSION
    } {
        SignatureVersion::V1 => client_options.signer = Some(Arc::new(SignerV1 {})),
        SignatureVersion::V4 => client_options.signer = Some(Arc::new(SignerV4 {})),
    }
}

/// Resolves the URL style based on the provided configuration and updates the
/// client options. The URL style can be set to CName, Path, or VirtualHosted
/// based on the configuration options. If the endpoint is an IP address, the
/// URL style is set to Path.
pub fn resolve_url_style(config: &Config, client_options: &mut ClientOptions) {
    if config.use_cname.unwrap_or(false) {
        client_options.url_style = UrlStyle::CName;
    } else if config.use_path_style.unwrap_or(false) {
        client_options.url_style = UrlStyle::Path;
    } else {
        client_options.url_style = UrlStyle::VirtualHosted;
    }

    // if the endpoint is ip, set to path-style
    if let Some(endpoint) = &client_options.endpoint {
        if let Some(host_str) = endpoint.host_str() {
            if host_str.parse::<IpAddr>().is_ok() {
                client_options.url_style = UrlStyle::Path;
            }
        }
    }
}

/// Resolves the feature flags based on the provided configuration and updates
/// the client options. The feature flags control various features of the
/// client, such as CRC64 check for uploads and downloads.
///
/// Note: the CRC64 check flags are resolved here, but enforcement is not yet
/// implemented in the executor stack.
pub fn resolve_feature_flags(config: &Config, client_options: &mut ClientOptions) {
    if config.disable_download_crc64_check.unwrap_or(false) {
        client_options.feature_flags &= !FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD;
    }
    if config.disable_upload_crc64_check.unwrap_or(false) {
        client_options.feature_flags &= !FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD;
    }
}

/// Builds the user agent string based on the provided configuration.
/// If a custom user agent is specified, it is appended to the default user
/// agent string.
pub fn build_user_agent(config: &Config) -> String {
    match config.user_agent.as_ref() {
        Some(user_agent) => format!("{}/{}", DEFAULT_USER_AGENT.clone(), user_agent),
        None => DEFAULT_USER_AGENT.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_endpoint_with_custom_endpoint() {
        let config = Config::default().with_endpoint("https://custom-endpoint.com");
        let mut client_options = ClientOptions::default();

        resolve_endpoint(&config, &mut client_options);

        assert_eq!(
            client_options.endpoint.unwrap().as_str(),
            "https://custom-endpoint.com/"
        );
    }

    #[test]
    fn test_resolve_endpoint_with_valid_region() {
        let config = Config::default().with_region("hangzhou");
        let mut client_options = ClientOptions::default();

        resolve_endpoint(&config, &mut client_options);

        assert_eq!(
            client_options.endpoint.unwrap().as_str(),
            "https://oss-hangzhou.aliyuncs.com/"
        );
    }

    #[test]
    fn test_resolve_retryer_with_existing_retryer() {
        let config = Config::default();
        let mut client_options = ClientOptions {
            retryer: Some(Arc::new(StandardRetryer::new())),
            ..Default::default()
        };

        resolve_retryer(&config, &mut client_options);

        assert!(client_options.retryer.is_some());
    }

    #[test]
    fn test_resolve_retryer_without_existing_retryer() {
        let config = Config::default();
        let mut client_options = ClientOptions::default();

        resolve_retryer(&config, &mut client_options);

        assert!(client_options.retryer.is_some());
    }

    #[test]
    fn test_resolve_http_client_with_existing_http_client() {
        let config = Config::default();
        let mut client_options = ClientOptions {
            http_client: Some(
                transport::new_http_client_builder(&TransportConfig::default(), &[])
                    .unwrap()
                    .build()
                    .unwrap(),
            ),
            ..Default::default()
        };

        resolve_http_client(
            &config,
            &mut client_options,
            &mut ClientInnerOptions::default(),
        )
        .unwrap();

        assert!(client_options.http_client.is_some());
    }

    #[test]
    fn test_resolve_http_client_without_existing_http_client() {
        let config = Config::default();
        let mut client_options = ClientOptions::default();

        resolve_http_client(
            &config,
            &mut client_options,
            &mut ClientInnerOptions::default(),
        )
        .unwrap();

        assert!(client_options.http_client.is_some());
    }

    #[test]
    fn test_resolve_signer_with_existing_signer() {
        let config = Config::default();
        let mut client_options = ClientOptions {
            signer: Some(Arc::new(SignerV1 {})),
            ..Default::default()
        };

        resolve_signer(&config, &mut client_options);

        assert!(client_options.signer.is_some());
    }

    #[test]
    fn test_resolve_signer_without_existing_signer() {
        let config = Config::default();
        let mut client_options = ClientOptions::default();

        resolve_signer(&config, &mut client_options);

        assert!(client_options.signer.is_some());
    }

    #[test]
    fn test_resolve_url_style_with_cname() {
        let config = Config::default().with_use_cname(true);
        let mut client_options = ClientOptions::default();

        resolve_url_style(&config, &mut client_options);

        assert_eq!(client_options.url_style, UrlStyle::CName);
    }

    #[test]
    fn test_resolve_url_style_with_path_style() {
        let config = Config::default().with_use_path_style(true);
        let mut client_options = ClientOptions::default();

        resolve_url_style(&config, &mut client_options);

        assert_eq!(client_options.url_style, UrlStyle::Path);
    }

    #[test]
    fn test_resolve_url_style_with_virtual_hosted() {
        let config = Config::default();
        let mut client_options = ClientOptions::default();

        resolve_url_style(&config, &mut client_options);

        assert_eq!(client_options.url_style, UrlStyle::VirtualHosted);
    }

    #[test]
    fn test_resolve_url_style_with_ip_endpoint() {
        let config = Config::default().with_endpoint("https://192.168.0.1");
        let mut client_options = ClientOptions::default();

        resolve_endpoint(&config, &mut client_options); // resolve endpoint first
        resolve_url_style(&config, &mut client_options);

        assert_eq!(client_options.url_style, UrlStyle::Path);
    }

    #[test]
    fn test_resolve_feature_flags_with_disabled_download_crc64_check() {
        let config = Config::default().with_disable_download_crc64_check(true);
        let mut client_options = ClientOptions {
            feature_flags: FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD,
            ..Default::default()
        };

        resolve_feature_flags(&config, &mut client_options);

        assert!(client_options.feature_flags.is_empty());
    }

    #[test]
    fn test_resolve_feature_flags_with_disabled_upload_crc64_check() {
        let config = Config::default().with_disable_upload_crc64_check(true);
        let mut client_options = ClientOptions {
            feature_flags: FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD,
            ..Default::default()
        };

        resolve_feature_flags(&config, &mut client_options);

        assert!(client_options.feature_flags.is_empty());
    }

    #[test]
    fn test_build_user_agent_with_default_user_agent() {
        let config = Config::default();

        let user_agent = build_user_agent(&config);

        assert_eq!(user_agent, *DEFAULT_USER_AGENT);
    }

    #[test]
    fn test_build_user_agent_with_custom_user_agent() {
        let config = Config::default().with_user_agent("CustomAgent/1.0");

        let user_agent = build_user_agent(&config);

        assert!(user_agent.starts_with("alibabacloud-oss-sdk-rust-v2/"));
        assert!(user_agent.ends_with("/CustomAgent/1.0"));
    }
}
