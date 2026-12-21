//! Client configuration: the knobs a [`crate::client::Client`] is assembled from.

use std::sync::Arc;
use std::time::Duration;

use crate::SignatureVersion;
use crate::credential::CredentialsProvider;
use crate::log::{LogLevel, LogPrinter};
use crate::retry::Retryer;
use crate::signer::Signer;
use crate::transport::HttpTransport;

/// User-facing configuration for constructing a [`crate::client::Client`].
///
/// All fields are optional. Unset fields are resolved to their defaults during
/// client construction, so changing a `Config` afterwards does not reach a client
/// already built from it.
#[derive(Default, Clone)]
pub struct Config {
    /// The region in which the bucket is located.
    pub region: Option<String>,

    /// The domain names that other services can use to access OSS.
    /// When set, overrides the endpoint derived from [`Config::region`].
    pub endpoint: Option<String>,

    /// Specifies the maximum number of attempts an API client will call an
    /// operation that fails with a retryable error.
    pub retry_max_attempts: Option<u32>,

    /// Guides how HTTP requests should be retried in case of recoverable failures.
    /// Defaults to a `StandardRetryer` with a full-jitter backoff if not set.
    pub retryer: Option<Arc<dyn Retryer>>,

    /// The HTTP transport to invoke API calls with.
    /// Defaults to a reqwest-based transport if not set.
    pub http_transport: Option<Arc<dyn HttpTransport>>,

    /// The credentials provider to use when signing requests.
    pub credentials_provider: Option<Arc<dyn CredentialsProvider>>,

    /// Allows you to enable the client to use path-style addressing, i.e.,
    /// `https://oss-cn-hangzhou.aliyuncs.com/bucket/key`.
    /// By default, the OSS client uses virtual hosted addressing, i.e.,
    /// `https://bucket.oss-cn-hangzhou.aliyuncs.com/key`.
    pub use_path_style: Option<bool>,

    /// If the endpoint is a CName, set this flag to true.
    pub use_cname: Option<bool>,

    /// If the endpoint is a short-alias host, set this flag to true.
    /// Only the agentic clients address buckets through an alias host label.
    pub use_virtual_hosted_alias: Option<bool>,

    /// The connect timeout. The default is 5 seconds.
    pub connect_timeout: Option<Duration>,

    /// The read and write timeout. The default is 10 seconds.
    /// It is the span one read of a response body or one write of a request body
    /// is allowed to take without a chunk moving, restarting at every chunk that
    /// does, and the wait for a response head of a request that hands its body out.
    /// A request that streams neither way is bounded by it from its send to its
    /// last byte.
    pub read_write_timeout: Option<Duration>,

    /// The absolute span of a request, from its send to the last byte of its body.
    /// The default is 60 seconds. It covers a body handed out as a stream as well,
    /// and a large transfer over a slow link asks for a larger one. A request that
    /// streams neither way is bounded by the shorter of it and the read and write
    /// timeout.
    pub timeout: Option<Duration>,

    /// Skip server certificate verification.
    pub insecure_skip_verify: Option<bool>,

    /// Enable http redirect or not. Default is disable.
    pub enabled_redirect: Option<bool>,

    /// The proxy setting, i.e. `http://10.10.1.10:3128`.
    pub proxy_host: Option<String>,

    /// Read the proxy setting from the environment variables: `all_proxy`, or the
    /// `http_proxy` and `https_proxy` pair, each in either case.
    pub proxy_from_environment: Option<bool>,

    /// The signature version when signing requests. Valid values are V4 and V1.
    /// The default is V4.
    pub signature_version: Option<SignatureVersion>,

    /// Custom signer instance. When set, overrides [`Config::signature_version`].
    pub signer: Option<Arc<dyn Signer>>,

    /// The level of the output log. Default is [`LogLevel::Off`].
    pub log_level: Option<LogLevel>,

    /// An interface for the SDK to log messages to.
    /// Defaults to a `StandardLogPrinter` writing to stdout if not set.
    pub log_printer: Option<Arc<dyn LogPrinter>>,

    /// Forces the endpoint to be resolved as HTTP.
    /// Set this to true to disable SSL.
    pub disable_ssl: Option<bool>,

    /// Dual-stack endpoints are provided in some regions.
    /// This allows an IPv4 client and an IPv6 client to access a bucket by using the
    /// same endpoint. Set this to true to use a dual-stack endpoint for the requests.
    pub use_dual_stack_endpoint: Option<bool>,

    /// OSS provides the transfer acceleration feature to accelerate data transfers of
    /// uploads and downloads across countries and regions. Set this to true to use an
    /// accelerate endpoint for the requests.
    pub use_accelerate_endpoint: Option<bool>,

    /// You can use an internal endpoint to communicate between Alibaba Cloud services
    /// located within the same region over the internal network. You are not charged
    /// for the traffic generated over the internal network. Set this to true to use an
    /// internal endpoint for the requests.
    pub use_internal_endpoint: Option<bool>,

    /// Disable CRC64 integrity check for uploads.
    /// When not set (default), CRC64 is checked for PutObject, AppendObject and
    /// UploadPart.
    pub disable_upload_crc64_check: Option<bool>,

    /// Disable CRC64 integrity check for downloads.
    /// When not set (default), CRC64 is checked for the whole-object download paths,
    /// which this SDK does not have yet.
    pub disable_download_crc64_check: Option<bool>,

    /// Disable automatic clock skew correction.
    /// When not set (default), the SDK detects and corrects clock skew.
    pub disable_clock_skew_correction: Option<bool>,

    /// Disable automatic Content-Type detection based on the object name.
    /// When not set (default), Content-Type is auto-detected for PutObject,
    /// AppendObject and InitiateMultipartUpload.
    pub disable_auto_detect_mime_type: Option<bool>,

    /// Additional signable headers to include in the request signature.
    pub additional_headers: Vec<String>,

    /// The optional user specific identifier appended to the User-Agent header.
    pub user_agent: Option<String>,

    /// The account id, required by the agentic bucket client to resolve the
    /// physical bucket name. Must be pure digits when set.
    pub account_id: Option<String>,
}

impl Config {
    /// Creates a default configuration with all fields unset.
    pub fn new() -> Self {
        Config::default()
    }

    /// Returns the SDK's default configuration, with the log level taken from the
    /// `OSS_SDK_LOG_LEVEL` environment variable.
    pub fn load_default_config() -> Self {
        let mut config = Config::new();
        // load from env
        if let Ok(log_level_string) = std::env::var("OSS_SDK_LOG_LEVEL") {
            let log_level = LogLevel::from(log_level_string.as_str());
            if log_level != LogLevel::Off {
                config.log_level = Some(log_level);
            }
        }
        config
    }

    pub fn with_region(mut self, region: &str) -> Self {
        self.region = Some(region.to_string());
        self
    }

    pub fn with_endpoint(mut self, endpoint: &str) -> Self {
        self.endpoint = Some(endpoint.to_string());
        self
    }

    pub fn with_retry_max_attempts(mut self, retry_max_attempts: u32) -> Self {
        self.retry_max_attempts = Some(retry_max_attempts);
        self
    }

    pub fn with_retryer(mut self, retryer: Arc<dyn Retryer>) -> Self {
        self.retryer = Some(retryer);
        self
    }

    pub fn with_http_transport(mut self, http_transport: Arc<dyn HttpTransport>) -> Self {
        self.http_transport = Some(http_transport);
        self
    }

    pub fn with_credentials_provider(
        mut self,
        credentials_provider: Arc<dyn CredentialsProvider>,
    ) -> Self {
        self.credentials_provider = Some(credentials_provider);
        self
    }

    pub fn with_use_path_style(mut self, use_path_style: bool) -> Self {
        self.use_path_style = Some(use_path_style);
        self
    }

    pub fn with_use_cname(mut self, use_cname: bool) -> Self {
        self.use_cname = Some(use_cname);
        self
    }

    pub fn with_use_virtual_hosted_alias(mut self, use_virtual_hosted_alias: bool) -> Self {
        self.use_virtual_hosted_alias = Some(use_virtual_hosted_alias);
        self
    }

    pub fn with_connect_timeout(mut self, connect_timeout: Duration) -> Self {
        self.connect_timeout = Some(connect_timeout);
        self
    }

    pub fn with_read_write_timeout(mut self, read_write_timeout: Duration) -> Self {
        self.read_write_timeout = Some(read_write_timeout);
        self
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    pub fn with_insecure_skip_verify(mut self, insecure_skip_verify: bool) -> Self {
        self.insecure_skip_verify = Some(insecure_skip_verify);
        self
    }

    pub fn with_enabled_redirect(mut self, enabled_redirect: bool) -> Self {
        self.enabled_redirect = Some(enabled_redirect);
        self
    }

    pub fn with_proxy_host(mut self, proxy_host: &str) -> Self {
        self.proxy_host = Some(proxy_host.to_string());
        self
    }

    pub fn with_proxy_from_environment(mut self, proxy_from_environment: bool) -> Self {
        self.proxy_from_environment = Some(proxy_from_environment);
        self
    }

    pub fn with_signature_version(mut self, signature_version: SignatureVersion) -> Self {
        self.signature_version = Some(signature_version);
        self
    }

    pub fn with_signer(mut self, signer: Arc<dyn Signer>) -> Self {
        self.signer = Some(signer);
        self
    }

    pub fn with_log_level(mut self, log_level: LogLevel) -> Self {
        self.log_level = Some(log_level);
        self
    }

    pub fn with_log_printer(mut self, log_printer: Arc<dyn LogPrinter>) -> Self {
        self.log_printer = Some(log_printer);
        self
    }

    pub fn with_disable_ssl(mut self, disable_ssl: bool) -> Self {
        self.disable_ssl = Some(disable_ssl);
        self
    }

    pub fn with_use_dual_stack_endpoint(mut self, use_dual_stack_endpoint: bool) -> Self {
        self.use_dual_stack_endpoint = Some(use_dual_stack_endpoint);
        self
    }

    pub fn with_use_accelerate_endpoint(mut self, use_accelerate_endpoint: bool) -> Self {
        self.use_accelerate_endpoint = Some(use_accelerate_endpoint);
        self
    }

    pub fn with_use_internal_endpoint(mut self, use_internal_endpoint: bool) -> Self {
        self.use_internal_endpoint = Some(use_internal_endpoint);
        self
    }

    pub fn with_disable_upload_crc64_check(mut self, disable_upload_crc64_check: bool) -> Self {
        self.disable_upload_crc64_check = Some(disable_upload_crc64_check);
        self
    }

    pub fn with_disable_download_crc64_check(mut self, disable_download_crc64_check: bool) -> Self {
        self.disable_download_crc64_check = Some(disable_download_crc64_check);
        self
    }

    pub fn with_disable_clock_skew_correction(
        mut self,
        disable_clock_skew_correction: bool,
    ) -> Self {
        self.disable_clock_skew_correction = Some(disable_clock_skew_correction);
        self
    }

    pub fn with_disable_auto_detect_mime_type(
        mut self,
        disable_auto_detect_mime_type: bool,
    ) -> Self {
        self.disable_auto_detect_mime_type = Some(disable_auto_detect_mime_type);
        self
    }

    pub fn with_additional_headers(mut self, additional_headers: Vec<String>) -> Self {
        self.additional_headers = additional_headers;
        self
    }

    pub fn with_user_agent(mut self, user_agent: &str) -> Self {
        self.user_agent = Some(user_agent.to_string());
        self
    }

    pub fn with_account_id(mut self, account_id: &str) -> Self {
        self.account_id = Some(account_id.to_string());
        self
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::log::StandardLogPrinter;

    #[test]
    fn test_new() {
        let config = Config::new();
        assert!(config.region.is_none());
        assert!(config.endpoint.is_none());
        assert!(config.retry_max_attempts.is_none());
        assert!(config.retryer.is_none());
        assert!(config.http_transport.is_none());
        assert!(config.credentials_provider.is_none());
        assert!(config.use_path_style.is_none());
        assert!(config.use_cname.is_none());
        assert!(config.use_virtual_hosted_alias.is_none());
        assert!(config.connect_timeout.is_none());
        assert!(config.read_write_timeout.is_none());
        assert!(config.timeout.is_none());
        assert!(config.insecure_skip_verify.is_none());
        assert!(config.enabled_redirect.is_none());
        assert!(config.proxy_host.is_none());
        assert!(config.proxy_from_environment.is_none());
        assert!(config.signature_version.is_none());
        assert!(config.signer.is_none());
        assert!(config.log_level.is_none());
        assert!(config.log_printer.is_none());
        assert!(config.disable_ssl.is_none());
        assert!(config.use_dual_stack_endpoint.is_none());
        assert!(config.use_accelerate_endpoint.is_none());
        assert!(config.use_internal_endpoint.is_none());
        assert!(config.disable_upload_crc64_check.is_none());
        assert!(config.disable_download_crc64_check.is_none());
        assert!(config.disable_clock_skew_correction.is_none());
        assert!(config.disable_auto_detect_mime_type.is_none());
        assert!(config.additional_headers.is_empty());
        assert!(config.user_agent.is_none());
        assert!(config.account_id.is_none());
    }

    #[test]
    #[serial_test::serial]
    fn test_load_default_config_with_log_level() {
        // Edition 2024 makes the environment mutable only through `unsafe`; this test is
        // serialized so no other thread reads the variable while it is set.
        unsafe { std::env::set_var("OSS_SDK_LOG_LEVEL", "debug") };
        let config = Config::load_default_config();
        assert_eq!(config.log_level, Some(LogLevel::Debug));
        unsafe { std::env::remove_var("OSS_SDK_LOG_LEVEL") };
    }

    #[test]
    fn test_with_region() {
        let config = Config::new().with_region("hangzhou");
        assert_eq!(config.region, Some("hangzhou".to_string()));
    }

    #[test]
    fn test_with_endpoint() {
        let config = Config::new().with_endpoint("oss-cn-hangzhou.aliyuncs.com");
        assert_eq!(
            config.endpoint,
            Some("oss-cn-hangzhou.aliyuncs.com".to_string())
        );
    }

    #[test]
    fn test_with_retry_max_attempts() {
        let config = Config::new().with_retry_max_attempts(3);
        assert_eq!(config.retry_max_attempts, Some(3));
    }

    #[test]
    fn test_with_retryer() {
        let config = Config::new().with_retryer(Arc::new(crate::retry::NopRetryer::new()));
        assert!(config.retryer.is_some());
    }

    #[test]
    fn test_with_http_transport() {
        let transport = crate::transport::ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let config = Config::new().with_http_transport(Arc::new(transport));
        assert!(config.http_transport.is_some());
    }

    #[test]
    fn test_with_credentials_provider() {
        let config = Config::new()
            .with_credentials_provider(Arc::new(crate::credential::AnonymousCredentialsProvider));
        assert!(config.credentials_provider.is_some());
    }

    #[test]
    fn test_with_use_path_style() {
        let config = Config::new().with_use_path_style(true);
        assert_eq!(config.use_path_style, Some(true));
    }

    #[test]
    fn test_with_use_cname() {
        let config = Config::new().with_use_cname(true);
        assert_eq!(config.use_cname, Some(true));
    }

    #[test]
    fn test_with_use_virtual_hosted_alias() {
        let config = Config::new().with_use_virtual_hosted_alias(true);
        assert_eq!(config.use_virtual_hosted_alias, Some(true));
    }

    #[test]
    fn test_with_account_id() {
        let config = Config::new().with_account_id("1234567890");
        assert_eq!(config.account_id, Some("1234567890".to_string()));
    }

    #[test]
    fn test_with_connect_timeout() {
        let config = Config::new().with_connect_timeout(Duration::from_secs(30));
        assert_eq!(config.connect_timeout, Some(Duration::from_secs(30)));
    }

    #[test]
    fn test_with_read_write_timeout() {
        let config = Config::new().with_read_write_timeout(Duration::from_secs(30));
        assert_eq!(config.read_write_timeout, Some(Duration::from_secs(30)));
    }

    #[test]
    fn test_with_timeout() {
        let config = Config::new().with_timeout(Duration::from_secs(60));
        assert_eq!(config.timeout, Some(Duration::from_secs(60)));
    }

    #[test]
    fn test_with_insecure_skip_verify() {
        let config = Config::new().with_insecure_skip_verify(true);
        assert_eq!(config.insecure_skip_verify, Some(true));
    }

    #[test]
    fn test_with_enabled_redirect() {
        let config = Config::new().with_enabled_redirect(true);
        assert_eq!(config.enabled_redirect, Some(true));
    }

    #[test]
    fn test_with_proxy_host() {
        let config = Config::new().with_proxy_host("127.0.0.1:8080");
        assert_eq!(config.proxy_host, Some("127.0.0.1:8080".to_string()));
    }

    #[test]
    fn test_with_proxy_from_environment() {
        let config = Config::new().with_proxy_from_environment(true);
        assert_eq!(config.proxy_from_environment, Some(true));
    }

    #[test]
    fn test_with_signature_version() {
        let config = Config::new().with_signature_version(SignatureVersion::V4);
        assert_eq!(config.signature_version, Some(SignatureVersion::V4));
    }

    #[test]
    fn test_with_signer() {
        let config = Config::new().with_signer(Arc::new(crate::signer::NopSigner));
        assert!(config.signer.is_some());
    }

    #[test]
    fn test_with_log_level() {
        let config = Config::new().with_log_level(LogLevel::Debug);
        assert_eq!(config.log_level, Some(LogLevel::Debug));
    }

    #[test]
    fn test_with_log_printer() {
        let config = Config::new().with_log_printer(Arc::new(StandardLogPrinter::default()));
        assert!(config.log_printer.is_some());
    }

    #[test]
    fn test_with_disable_ssl() {
        let config = Config::new().with_disable_ssl(true);
        assert_eq!(config.disable_ssl, Some(true));
    }

    #[test]
    fn test_with_use_dual_stack_endpoint() {
        let config = Config::new().with_use_dual_stack_endpoint(true);
        assert_eq!(config.use_dual_stack_endpoint, Some(true));
    }

    #[test]
    fn test_with_use_accelerate_endpoint() {
        let config = Config::new().with_use_accelerate_endpoint(true);
        assert_eq!(config.use_accelerate_endpoint, Some(true));
    }

    #[test]
    fn test_with_use_internal_endpoint() {
        let config = Config::new().with_use_internal_endpoint(true);
        assert_eq!(config.use_internal_endpoint, Some(true));
    }

    #[test]
    fn test_with_disable_upload_crc64_check() {
        let config = Config::new().with_disable_upload_crc64_check(true);
        assert_eq!(config.disable_upload_crc64_check, Some(true));
    }

    #[test]
    fn test_with_disable_download_crc64_check() {
        let config = Config::new().with_disable_download_crc64_check(true);
        assert_eq!(config.disable_download_crc64_check, Some(true));
    }

    #[test]
    fn test_with_disable_clock_skew_correction() {
        let config = Config::new().with_disable_clock_skew_correction(true);
        assert_eq!(config.disable_clock_skew_correction, Some(true));
    }

    #[test]
    fn test_with_disable_auto_detect_mime_type() {
        let config = Config::new().with_disable_auto_detect_mime_type(true);
        assert_eq!(config.disable_auto_detect_mime_type, Some(true));
    }

    #[test]
    fn test_with_additional_headers() {
        let headers = vec![
            "Content-Type: application/json".to_string(),
            "X-Custom-Header: value".to_string(),
        ];
        let config = Config::new().with_additional_headers(headers.clone());
        assert_eq!(config.additional_headers, headers);
        // Add assertions for other fields
    }

    #[test]
    fn test_with_user_agent() {
        let config = Config::new().with_user_agent("MyApp/1.0");
        assert_eq!(config.user_agent, Some("MyApp/1.0".to_string()));
        // Add assertions for other fields
    }
}
