mod budget;
mod message;
mod reqwest_http;

use std::time::Duration;

use async_trait::async_trait;

pub use self::message::*;
pub use self::reqwest_http::*;
// The body type lives in the public types layer and is named here as well.
pub use crate::ResponseBody;

/// Time allowed to establish a connection.
pub(crate) const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Budget of one read of a response body or one write of a request body. A send that
/// streams neither way is bounded by it as a deadline from its send to its last byte.
pub(crate) const DEFAULT_READ_WRITE_TIMEOUT: Duration = Duration::from_secs(10);

/// Time an idle connection is kept before being closed.
pub(crate) const DEFAULT_IDLE_CONNECTION_TIMEOUT: Duration = Duration::from_secs(50);

/// Span before the first TCP keep-alive probe, and the interval between probes.
pub(crate) const DEFAULT_KEEP_ALIVE_TIMEOUT: Duration = Duration::from_secs(30);

/// Number of idle connections kept per host.
pub(crate) const DEFAULT_MAX_CONNECTIONS: usize = 100;

/// Absolute span of a send: from the send of the request to the last byte of its
/// body, however that body is handed over. A send that streams either way names it on
/// its request; one that streams neither way names the shorter of it and the
/// read/write budget.
pub(crate) const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// Per-send transport knobs: overrides that apply to a single request
/// attempt.
#[derive(Default, Clone, Copy)]
pub struct RequestOptions {
    /// Read/write budget of one read or one write of this send, overriding the
    /// budget the transport was built with. It is each read of a streamed body or
    /// each write of a streamed request body, restarting whenever a chunk moves, and
    /// the wait for a response head of a send that hands its body out. A send that
    /// streams neither way is bounded by it from its send to its last byte, and that
    /// bound is the deadline its request carries.
    ///
    /// An unset budget is the one the transport was built with. `Some(Duration::MAX)` is a
    /// disabled budget: the send keeps its `timeout` as its only deadline, and an
    /// implementor starts no stall clock, leaving out the wait for a response head, the
    /// watch over uploaded chunks and the budget measured between body chunks. The client
    /// merges in that value for
    /// [`OperationOptions::timeout_only`](crate::OperationOptions::timeout_only). Every
    /// other budget is a budget, `Duration::ZERO` included.
    pub read_write_timeout: Option<Duration>,
    /// Absolute span of this send, overriding the span the transport was built with.
    /// It runs to the last byte of the body, whether the body is read here or handed
    /// over as a stream, and caps the budget of a send that streams neither way.
    pub timeout: Option<Duration>,
    /// Hand the body to the caller as a stream instead of reading it here. A
    /// success whose body states a length of 64 KiB or less is read here under
    /// one read/write budget whatever this flag says. Off by default: a response
    /// then leaves the transport with a buffered body.
    pub stream_response: bool,
    /// The request body is a transfer, taken a chunk at a time. Such a send runs
    /// under the absolute span, and the chunks that stop moving end it.
    pub stream_request: bool,
}

/// Sends requests on an HTTP stack. The default implementation is
/// [`ReqwestHttpTransport`]; tests and custom platforms may substitute their
/// own.
// `async_trait` adds `#[must_use]` to a future that is already `#[must_use]`.
#[allow(clippy::double_must_use)]
#[async_trait]
pub trait HttpTransport: Send + Sync {
    /// Sends one request attempt and returns the response. Retryable transport
    /// failures are reported as errors so the retryer can act.
    ///
    /// The body is a [`ResponseBody::Stream`] only when
    /// [`RequestOptions::stream_response`] is set, the response is a success
    /// other than 203, and the response states a length above 64 KiB or states
    /// no length; every other body is buffered. An error response body is always
    /// buffered.
    ///
    /// A [`RequestOptions::read_write_timeout`] of `Some(Duration::MAX)` is a disabled
    /// budget: the attempt keeps its `timeout` as the only deadline, and no head, upload
    /// or body-chunk clock is started.
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>>;
}

/// Configuration options for the HTTP transport.
///
/// # Note
///
/// All fields are optional for merging other configurations
#[allow(clippy::type_complexity)]
#[derive(Clone)]
pub struct TransportConfig {
    /// The timeout for establishing a connection.
    pub connect_timeout: Option<Duration>,
    /// The timeout for read and write operations: the span one read of a response
    /// body or one write of a request body is allowed to take without a chunk
    /// moving, restarting at every chunk that does, and the wait for a response head
    /// of a send that hands its body out. A send that streams neither way is bounded
    /// by it from its send to its last byte.
    pub read_write_timeout: Option<Duration>,
    /// The absolute span of a send: from the send of the request to the last byte of
    /// its body, however that body is handed over. A send that streams either way is
    /// bounded by it alone, and a send that streams neither way by the shorter of it
    /// and the read/write budget. The default is 60 seconds.
    pub timeout: Option<Duration>,
    /// The timeout for idle connections.
    pub idle_connection_timeout: Option<Duration>,
    /// The timeout for TCP keep-alive probes on an established connection, used
    /// both as the idle time before the first probe and as the interval between
    /// probes.
    pub keep_alive_timeout: Option<Duration>,
    /// Indicates whether redirects are enabled.
    pub enabled_redirect: Option<bool>,
    /// Indicates whether to skip verification of TLS certificates.
    pub insecure_skip_verify: Option<bool>,
    /// The maximum number of idle connections kept per host.
    pub max_connections: Option<usize>,
    /// The minimum version of TLS to use, given as a protocol version string:
    /// `"1.2"` or `"1.3"`. A `tls`/`tlsv` prefix, `-`/`_` separators and letter
    /// case are all accepted, so `"TLSv1.3"`, `"tls-1.3"` and `"TLS_1_3"` mean
    /// the same as `"1.3"`. TLS 1.0 and 1.1 are not offered; they are
    /// deprecated by RFC 8996. An empty or unrecognized value falls back to the
    /// transport default of TLS 1.2.
    pub tls_min_version: Option<String>,
    /// The HTTP and HTTPS proxy to use, given as a URL string.
    pub all_proxy: Option<String>,
    /// Indicates whether to use the proxy specified in the environment
    /// variables. Only valid when `all_proxy` is not set.
    pub use_env_proxy: Option<bool>,
}

impl Default for TransportConfig {
    fn default() -> Self {
        TransportConfig {
            connect_timeout: Some(DEFAULT_CONNECT_TIMEOUT),
            read_write_timeout: Some(DEFAULT_READ_WRITE_TIMEOUT),
            timeout: Some(DEFAULT_TIMEOUT),
            idle_connection_timeout: Some(DEFAULT_IDLE_CONNECTION_TIMEOUT),
            keep_alive_timeout: Some(DEFAULT_KEEP_ALIVE_TIMEOUT),
            enabled_redirect: None,
            insecure_skip_verify: None,
            max_connections: None,
            tls_min_version: None,
            all_proxy: None,
            use_env_proxy: Some(true),
        }
    }
}

impl TransportConfig {
    /// Merge the configuration settings from another `TransportConfig` instance
    /// into the current instance.
    pub fn merge_in(&mut self, other: &TransportConfig) {
        if let Some(connect_timeout) = other.connect_timeout {
            self.connect_timeout = Some(connect_timeout);
        }
        if let Some(read_write_timeout) = other.read_write_timeout {
            self.read_write_timeout = Some(read_write_timeout);
        }
        if let Some(timeout) = other.timeout {
            self.timeout = Some(timeout);
        }
        if let Some(idle_connection_timeout) = other.idle_connection_timeout {
            self.idle_connection_timeout = Some(idle_connection_timeout);
        }
        if let Some(keep_alive_timeout) = other.keep_alive_timeout {
            self.keep_alive_timeout = Some(keep_alive_timeout);
        }
        if let Some(enabled_redirect) = other.enabled_redirect {
            self.enabled_redirect = Some(enabled_redirect);
        }
        if let Some(insecure_skip_verify) = other.insecure_skip_verify {
            self.insecure_skip_verify = Some(insecure_skip_verify);
        }
        if let Some(max_connections) = other.max_connections {
            self.max_connections = Some(max_connections);
        }
        if let Some(tls_min_version) = &other.tls_min_version {
            self.tls_min_version = Some(tls_min_version.clone());
        }
        if let Some(http_proxy) = &other.all_proxy {
            self.all_proxy = Some(http_proxy.clone());
        }
        if let Some(http_proxy_env) = other.use_env_proxy {
            self.use_env_proxy = Some(http_proxy_env);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_in() {
        let mut config1 = TransportConfig::default();

        // Modify some fields in config2
        let config2 = TransportConfig {
            connect_timeout: Some(Duration::from_secs(3)),
            read_write_timeout: Some(Duration::from_secs(6)),
            timeout: Some(Duration::from_secs(30)),
            idle_connection_timeout: Some(Duration::from_secs(12)),
            keep_alive_timeout: Some(Duration::from_secs(15)),
            enabled_redirect: Some(true),
            insecure_skip_verify: Some(true),
            max_connections: Some(50),
            tls_min_version: Some("1.3".to_string()),
            all_proxy: Some("http://proxy.example.com".to_string()),
            use_env_proxy: Some(false),
        };

        // Merge config2 into config1
        config1.merge_in(&config2);

        // Check if the fields in config1 are updated correctly
        assert_eq!(config1.connect_timeout, Some(Duration::from_secs(3)));
        assert_eq!(config1.read_write_timeout, Some(Duration::from_secs(6)));
        assert_eq!(config1.timeout, Some(Duration::from_secs(30)));
        assert_eq!(
            config1.idle_connection_timeout,
            Some(Duration::from_secs(12))
        );
        assert_eq!(config1.keep_alive_timeout, Some(Duration::from_secs(15)));
        assert_eq!(config1.enabled_redirect, Some(true));
        assert_eq!(config1.insecure_skip_verify, Some(true));
        assert_eq!(config1.max_connections, Some(50));
        assert_eq!(config1.tls_min_version, Some("1.3".to_string()));
        assert_eq!(
            config1.all_proxy,
            Some("http://proxy.example.com".to_string())
        );
        assert_eq!(config1.use_env_proxy, Some(false));

        // A field the merged configuration leaves unset keeps its value.
        let quiet = TransportConfig {
            read_write_timeout: None,
            timeout: None,
            idle_connection_timeout: None,
            ..Default::default()
        };
        config1.merge_in(&quiet);
        assert_eq!(config1.read_write_timeout, Some(Duration::from_secs(6)));
        assert_eq!(config1.timeout, Some(Duration::from_secs(30)));
        assert_eq!(
            config1.idle_connection_timeout,
            Some(Duration::from_secs(12))
        );
    }

    #[test]
    fn test_default_timeouts() {
        let config = TransportConfig::default();

        assert_eq!(config.connect_timeout, Some(Duration::from_secs(5)));
        assert_eq!(config.read_write_timeout, Some(Duration::from_secs(10)));
        assert_eq!(config.timeout, Some(Duration::from_secs(60)));
        assert_eq!(
            config.idle_connection_timeout,
            Some(Duration::from_secs(50))
        );
        assert_eq!(config.keep_alive_timeout, Some(Duration::from_secs(30)));
    }
}
