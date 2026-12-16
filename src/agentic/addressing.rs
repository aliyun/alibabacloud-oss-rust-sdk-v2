//! Agentic addressing: the physical bucket name an agentic request is signed
//! with, the host it reaches, and the configuration checks that gate both.

use std::sync::Arc;

use url::Url;

use crate::client::{BucketNameResolver, ClientOptions, ClientOptionsFn, EndpointProvider};
use crate::config::Config;
use crate::types::{
    ClientError, OperationInput, UrlStyle, new_err_param_invalid, new_err_param_required,
};
use crate::utils::{is_valid_account_id, is_valid_region, url_encode_path};

/// The suffix the agentic bucket namespace appends to every full name.
pub(crate) const AGENTIC_BUCKET_SUFFIX: &str = "ab-apsr";
/// The suffix the bucket space namespace appends to every full name.
pub(crate) const BUCKET_SPACE_SUFFIX: &str = "bs-apsr";
/// The literal host-label segment that stands in for the account id and region.
const ALIAS_TOKEN: &str = "alias";
/// The largest a leftmost DNS label may be.
const MAX_HOST_LABEL_LENGTH: usize = 63;
/// The `User-Agent` prefix a client created here adds.
const AGENTIC_USER_AGENT: &str = "agentic-client";

/// Expands `bucket` to `{bucket}-{account_id}-{region}-{suffix}`.
pub(crate) fn build_full_name(
    bucket: &str,
    account_id: &str,
    region: &str,
    suffix: &str,
) -> String {
    format!("{}-{}-{}-{}", bucket, account_id, region, suffix)
}

/// Builds the short `{bucket}-alias-{suffix}` label, used only as the leftmost
/// DNS label; the signing name stays the full one.
fn build_alias_label(bucket: &str, suffix: &str) -> String {
    format!("{}-{}-{}", bucket, ALIAS_TOKEN, suffix)
}

/// Rejects a host label too long to resolve in DNS.
fn assert_host_label(label: &str) -> Result<(), ClientError> {
    if label.len() > MAX_HOST_LABEL_LENGTH {
        return Err(ClientError::new(
            "HostLabelTooLong",
            &format!(
                "the host label \"{}\" exceeds the maximum length of {} characters",
                label, MAX_HOST_LABEL_LENGTH
            ),
        ));
    }
    Ok(())
}

/// The account id or region setting that cannot expand a bucket name.
#[derive(Clone, Copy)]
enum ConfigError {
    AccountIdRequired,
    AccountIdInvalid,
    RegionRequired,
    RegionInvalid,
}

impl ConfigError {
    fn to_error(self) -> Box<dyn std::error::Error + Send + Sync> {
        match self {
            ConfigError::AccountIdRequired => new_err_param_required("Config.accountId"),
            ConfigError::AccountIdInvalid => new_err_param_invalid("Config.accountId"),
            ConfigError::RegionRequired => new_err_param_required("Config.region"),
            ConfigError::RegionInvalid => new_err_param_invalid("Config.region"),
        }
    }
}

/// Reports the first problem found in the two settings a bucket name is expanded
/// from. Both have to be set and well formed.
fn check_config(account_id: &str, region: &str) -> Option<ConfigError> {
    if account_id.is_empty() {
        return Some(ConfigError::AccountIdRequired);
    }
    if !is_valid_account_id(account_id) {
        return Some(ConfigError::AccountIdInvalid);
    }
    if region.is_empty() {
        return Some(ConfigError::RegionRequired);
    }
    if !is_valid_region(region) {
        return Some(ConfigError::RegionInvalid);
    }
    None
}

/// The scheme and the `host[:port]` authority a URL is built on.
struct ParsedEndpoint {
    scheme: String,
    host: String,
}

/// Splits a scheme-qualified endpoint string. A string without a host is not an
/// endpoint.
fn parse_endpoint(endpoint: &str) -> Option<ParsedEndpoint> {
    let url = Url::parse(endpoint).ok()?;
    let host = url.host_str()?;
    Some(ParsedEndpoint {
        scheme: url.scheme().to_string(),
        host: match url.port() {
            Some(port) => format!("{}:{}", host, port),
            None => host.to_string(),
        },
    })
}

/// Addresses and signs the requests of an agentic client. A short bucket name
/// resolves to `{bucket}-{account_id}-{region}-{suffix}`, which is the signing
/// name; [`AgenticProvider::build_url`] puts that name in the host or the path.
/// With the alias style the host label shrinks back to `{bucket}-alias-{suffix}`,
/// and only the signature keeps the full name.
pub(crate) struct AgenticProvider {
    account_id: String,
    region: String,
    endpoint: Option<ParsedEndpoint>,
    suffix: &'static str,
    url_style: UrlStyle,
    /// Found at construction and reported on the first use; absent when the
    /// settings are usable.
    config_error: Option<ConfigError>,
}

impl AgenticProvider {
    pub(crate) fn new(
        account_id: &str,
        region: &str,
        endpoint: Option<&str>,
        suffix: &'static str,
        url_style: UrlStyle,
    ) -> Self {
        Self {
            account_id: account_id.to_string(),
            region: region.to_string(),
            endpoint: endpoint.and_then(parse_endpoint),
            suffix,
            url_style,
            config_error: check_config(account_id, region),
        }
    }

    /// Expands `bucket` to its full name, for the URL and the signature.
    fn resolve_bucket_name(&self, bucket: &str) -> String {
        build_full_name(bucket, &self.account_id, &self.region, self.suffix)
    }

    /// The name the request is signed with. An input without a bucket signs none.
    /// Unusable settings leave gaps in the name; [`AgenticProvider::build_url`]
    /// reports them before it addresses.
    pub(crate) fn build_bucket_name(&self, input: &OperationInput) -> String {
        match input.bucket.as_ref() {
            Some(bucket) => self.resolve_bucket_name(bucket),
            None => String::new(),
        }
    }

    /// The operation URL without its query string, which the client appends and
    /// signs along with it.
    pub(crate) fn build_url(
        &self,
        input: &OperationInput,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let endpoint =
            self.endpoint
                .as_ref()
                .ok_or_else(|| -> Box<dyn std::error::Error + Send + Sync> {
                    new_err_param_invalid("Config.endpoint")
                })?;

        let mut host = endpoint.host.clone();
        let mut paths: Vec<String> = Vec::new();

        if let Some(bucket) = input.bucket.as_ref() {
            if let Some(error) = self.config_error {
                return Err(error.to_error());
            }

            match self.url_style {
                UrlStyle::VirtualHostedAlias => {
                    let label = build_alias_label(bucket, self.suffix);
                    assert_host_label(&label)?;
                    host = format!("{}.{}", label, host);
                }
                UrlStyle::Path => {
                    let full_name = self.resolve_bucket_name(bucket);
                    paths.push(full_name);
                    // Bucket-only URLs keep a trailing slash.
                    if input.key.is_none() {
                        paths.push(String::new());
                    }
                }
                // VirtualHosted and CName both address the bucket in the host.
                _ => {
                    let full_name = self.resolve_bucket_name(bucket);
                    assert_host_label(&full_name)?;
                    host = format!("{}.{}", full_name, host);
                }
            }
        }

        if let Some(key) = input.key.as_ref() {
            paths.push(url_encode_path(key));
        }

        Ok(format!(
            "{}://{}/{}",
            endpoint.scheme,
            host,
            paths.join("/")
        ))
    }
}

/// Installs the addressing that expands every bucket name before the URL and the
/// signature are built.
pub(crate) fn agentic_options_fn(config: &Config, suffix: &'static str) -> ClientOptionsFn {
    let account_id = config.account_id.clone().unwrap_or_default();
    let region = config.region.clone().unwrap_or_default();

    Arc::new(move |options: &mut ClientOptions| {
        let provider = Arc::new(AgenticProvider::new(
            &account_id,
            &region,
            options.endpoint.as_deref(),
            suffix,
            options.url_style.clone(),
        ));

        let resolver = {
            let provider = provider.clone();
            Arc::new(move |input: &OperationInput| provider.build_bucket_name(input))
                as BucketNameResolver
        };
        let url_provider =
            Arc::new(move |input: &OperationInput| provider.build_url(input)) as EndpointProvider;

        options.bucket_name_resolver = Some(resolver);
        options.endpoint_provider = Some(url_provider);
    })
}

/// Marks the client as an agentic one in its `User-Agent`, keeping the caller
/// identifier after it.
pub(crate) fn with_agentic_user_agent(config: &Config) -> Config {
    let mut copy = config.clone();
    copy.user_agent = match config.user_agent.as_ref() {
        Some(user_agent) => Some(format!("{}/{}", AGENTIC_USER_AGENT, user_agent)),
        None => Some(AGENTIC_USER_AGENT.to_string()),
    };
    copy
}

/// Builds the full bucket space name `{prefix}-{account_id}-{region}-bs-apsr` for
/// use with a plain [`crate::client::Client`]. The account id and the region are read
/// from the configuration once, and one helper serves every prefix. Nothing is
/// validated: a missing value leaves a gap in the name.
#[derive(Clone, Debug)]
pub struct BucketSpaceHelper {
    account_id: String,
    region: String,
}

impl BucketSpaceHelper {
    /// Reads the account id and the region out of `config`.
    pub fn new(config: &Config) -> Self {
        Self {
            account_id: config.account_id.clone().unwrap_or_default(),
            region: config.region.clone().unwrap_or_default(),
        }
    }

    /// Resolves a short bucket space prefix to its full bucket name.
    pub fn to_bucket_name(&self, prefix: &str) -> String {
        build_full_name(prefix, &self.account_id, &self.region, BUCKET_SPACE_SUFFIX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_provider(suffix: &'static str, url_style: UrlStyle) -> AgenticProvider {
        AgenticProvider::new(
            "1234567890123456",
            "cn-hangzhou",
            Some("https://oss-cn-hangzhou.aliyuncs.com"),
            suffix,
            url_style,
        )
    }

    fn input(bucket: Option<&str>, key: Option<&str>) -> OperationInput {
        OperationInput {
            bucket: bucket.map(str::to_string),
            key: key.map(str::to_string),
            ..Default::default()
        }
    }

    /// The error a client reports instead of addressing with unusable settings.
    fn error_text(error: Box<dyn std::error::Error + Send + Sync>) -> String {
        error.to_string()
    }

    #[test]
    fn test_build_full_name() {
        assert_eq!(
            build_full_name("my-agentic", "1234567890123456", "cn-hangzhou", "ab-apsr"),
            "my-agentic-1234567890123456-cn-hangzhou-ab-apsr"
        );
        assert_eq!(
            build_full_name("space", "", "cn-hangzhou", BUCKET_SPACE_SUFFIX),
            "space--cn-hangzhou-bs-apsr"
        );
    }

    #[test]
    fn test_build_alias_label() {
        assert_eq!(
            build_alias_label("my-agentic", AGENTIC_BUCKET_SUFFIX),
            "my-agentic-alias-ab-apsr"
        );
    }

    #[test]
    fn test_assert_host_label() {
        assert!(assert_host_label(&"a".repeat(MAX_HOST_LABEL_LENGTH)).is_ok());
        let label = "a".repeat(MAX_HOST_LABEL_LENGTH + 1);
        let error = assert_host_label(&label).unwrap_err();
        assert_eq!(error.code(), "HostLabelTooLong");
        assert_eq!(
            error.message(),
            format!(
                "the host label \"{}\" exceeds the maximum length of 63 characters",
                label
            )
        );
    }

    #[test]
    fn test_check_config() {
        assert!(check_config("1234567890123456", "cn-hangzhou").is_none());
        assert!(matches!(
            check_config("", "cn-hangzhou"),
            Some(ConfigError::AccountIdRequired)
        ));
        assert!(matches!(
            check_config("123abc", "cn-hangzhou"),
            Some(ConfigError::AccountIdInvalid)
        ));
        assert!(matches!(
            check_config("1234567890123456", ""),
            Some(ConfigError::RegionRequired)
        ));
        assert!(matches!(
            check_config("1234567890123456", "CN Hangzhou"),
            Some(ConfigError::RegionInvalid)
        ));
    }

    #[test]
    fn test_parse_endpoint() {
        let endpoint = parse_endpoint("https://oss-cn-hangzhou.aliyuncs.com").unwrap();
        assert_eq!(endpoint.scheme, "https");
        assert_eq!(endpoint.host, "oss-cn-hangzhou.aliyuncs.com");

        let endpoint = parse_endpoint("http://127.0.0.1:9000").unwrap();
        assert_eq!(endpoint.scheme, "http");
        assert_eq!(endpoint.host, "127.0.0.1:9000");

        assert!(parse_endpoint("not a url").is_none());
        assert!(parse_endpoint("file:///tmp/x").is_none());
    }

    #[test]
    fn test_build_bucket_name() {
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::VirtualHosted);
        assert_eq!(
            provider.build_bucket_name(&input(Some("my-agentic"), None)),
            "my-agentic-1234567890123456-cn-hangzhou-ab-apsr"
        );
        // The bucket space namespace is the only difference.
        assert_eq!(
            new_provider(BUCKET_SPACE_SUFFIX, UrlStyle::VirtualHosted)
                .build_bucket_name(&input(Some("space"), Some("key"))),
            "space-1234567890123456-cn-hangzhou-bs-apsr"
        );
        // An input without a bucket signs none.
        assert_eq!(provider.build_bucket_name(&input(None, None)), "");
    }

    #[test]
    fn test_build_url_virtual_hosted() {
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::VirtualHosted);
        assert_eq!(
            provider
                .build_url(&input(Some("my-agentic"), None))
                .unwrap(),
            "https://my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com/"
        );
        assert_eq!(
            provider
                .build_url(&input(Some("my-agentic"), Some("a/b c.txt")))
                .unwrap(),
            "https://my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com/a/b%20c.txt"
        );
    }

    #[test]
    fn test_build_url_cname_keeps_endpoint() {
        // A cname endpoint is already the bucket's own host, but the signature
        // still covers the full name.
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::CName);
        assert_eq!(
            provider
                .build_url(&input(Some("my-agentic"), Some("k")))
                .unwrap(),
            "https://my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com/k"
        );
    }

    #[test]
    fn test_build_url_path() {
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::Path);
        assert_eq!(
            provider
                .build_url(&input(Some("my-agentic"), None))
                .unwrap(),
            "https://oss-cn-hangzhou.aliyuncs.com/my-agentic-1234567890123456-cn-hangzhou-ab-apsr/"
        );
        assert_eq!(
            provider
                .build_url(&input(Some("my-agentic"), Some("key")))
                .unwrap(),
            "https://oss-cn-hangzhou.aliyuncs.com/my-agentic-1234567890123456-cn-hangzhou-ab-apsr/key"
        );
    }

    #[test]
    fn test_build_url_alias() {
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::VirtualHostedAlias);
        assert_eq!(
            provider
                .build_url(&input(Some("my-agentic"), Some("key")))
                .unwrap(),
            "https://my-agentic-alias-ab-apsr.oss-cn-hangzhou.aliyuncs.com/key"
        );
    }

    #[test]
    fn test_build_url_without_bucket() {
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::VirtualHosted);
        assert_eq!(
            provider.build_url(&input(None, None)).unwrap(),
            "https://oss-cn-hangzhou.aliyuncs.com/"
        );
    }

    #[test]
    fn test_build_url_guarded_host_label() {
        // A short name longer than 26 characters overflows the 63-character label.
        let long = "b".repeat(27);
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::VirtualHosted);
        let error = provider.build_url(&input(Some(&long), None)).unwrap_err();
        assert!(error_text(error).contains("exceeds the maximum length of 63"));

        // The alias label leaves out the account id and the region; the same
        // bucket fits it.
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::VirtualHostedAlias);
        assert!(provider.build_url(&input(Some(&long), None)).is_ok());

        // Path style has no label to guard.
        let provider = new_provider(AGENTIC_BUCKET_SUFFIX, UrlStyle::Path);
        assert!(provider.build_url(&input(Some(&long), None)).is_ok());
    }

    #[test]
    fn test_build_url_reports_config_error() {
        let bucket = input(Some("my-agentic"), None);

        let provider = AgenticProvider::new(
            "",
            "cn-hangzhou",
            Some("https://oss-cn-hangzhou.aliyuncs.com"),
            AGENTIC_BUCKET_SUFFIX,
            UrlStyle::VirtualHosted,
        );
        assert_eq!(
            error_text(provider.build_url(&bucket).unwrap_err()),
            "missing required field, Config.accountId."
        );

        let provider = AgenticProvider::new(
            "123abc",
            "cn-hangzhou",
            Some("https://oss-cn-hangzhou.aliyuncs.com"),
            AGENTIC_BUCKET_SUFFIX,
            UrlStyle::VirtualHosted,
        );
        assert_eq!(
            error_text(provider.build_url(&bucket).unwrap_err()),
            "invalid field, Config.accountId."
        );

        let provider = AgenticProvider::new(
            "1234567890123456",
            "",
            Some("https://oss-cn-hangzhou.aliyuncs.com"),
            AGENTIC_BUCKET_SUFFIX,
            UrlStyle::Path,
        );
        assert_eq!(
            error_text(provider.build_url(&bucket).unwrap_err()),
            "missing required field, Config.region."
        );

        // An operation that addresses no service level does not ask for them.
        assert!(provider.build_url(&input(None, None)).is_ok());
    }

    #[test]
    fn test_build_url_without_endpoint() {
        let provider = AgenticProvider::new(
            "1234567890123456",
            "cn-hangzhou",
            None,
            AGENTIC_BUCKET_SUFFIX,
            UrlStyle::VirtualHosted,
        );
        assert_eq!(
            error_text(
                provider
                    .build_url(&input(Some("my-agentic"), None))
                    .unwrap_err()
            ),
            "invalid field, Config.endpoint."
        );
    }

    #[test]
    fn test_with_agentic_user_agent() {
        let config = Config::new();
        assert_eq!(
            with_agentic_user_agent(&config).user_agent.as_deref(),
            Some("agentic-client")
        );

        let config = Config::new().with_user_agent("MyApp/1.0");
        assert_eq!(
            with_agentic_user_agent(&config).user_agent.as_deref(),
            Some("agentic-client/MyApp/1.0")
        );
        // The caller's configuration is left alone.
        assert_eq!(config.user_agent.as_deref(), Some("MyApp/1.0"));
    }

    #[test]
    fn test_bucket_space_helper() {
        let config = Config::new()
            .with_account_id("1234567890123456")
            .with_region("cn-hangzhou");
        assert_eq!(
            BucketSpaceHelper::new(&config).to_bucket_name("space"),
            "space-1234567890123456-cn-hangzhou-bs-apsr"
        );
        // An unset value leaves a gap.
        assert_eq!(
            BucketSpaceHelper::new(&Config::new()).to_bucket_name("space"),
            "space---bs-apsr"
        );
    }
}
