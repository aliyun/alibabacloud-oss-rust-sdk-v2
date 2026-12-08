use std::env;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::TryStreamExt;
use http::StatusCode;
use reqwest::{Client, ClientBuilder, Proxy, redirect, tls};
use url::Url;

use crate::ClientError;

use super::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage, TransportConfig,
};

/// The TLS version required when the configured value is absent or cannot be
/// recognized.
const DEFAULT_TLS_MIN_VERSION: tls::Version = tls::Version::TLS_1_2;

/// Maps the configured TLS version string onto the transport's TLS version,
/// accepting only `"1.2"` and `"1.3"`.
///
/// Comparison is case-insensitive, `_` and `-` are treated
/// as `.`, and a leading `tlsv` or `tls` is dropped, so `"1.3"`, `"TLSv1.3"`,
/// `"tls-1.3"` and `"TLS_1_3"` all select TLS 1.3. Anything else — including an
/// empty string and `None` — falls back to [`DEFAULT_TLS_MIN_VERSION`], so an
/// unknown value still yields a working client instead of an error and never
/// lowers the floor below TLS 1.2. TLS 1.0 and 1.1 are deliberately not
/// accepted; they are deprecated by RFC 8996.
fn to_tls_version(value: Option<&str>) -> tls::Version {
    let normalized = match value {
        Some(value) => value.trim().to_lowercase().replace(['_', '-'], "."),
        None => return DEFAULT_TLS_MIN_VERSION,
    };
    let normalized = match normalized
        .strip_prefix("tlsv")
        .or_else(|| normalized.strip_prefix("tls"))
    {
        Some(rest) => rest.trim_start_matches('.'),
        None => normalized.as_str(),
    };

    match normalized {
        "1.2" => tls::Version::TLS_1_2,
        "1.3" => tls::Version::TLS_1_3,
        _ => DEFAULT_TLS_MIN_VERSION,
    }
}

/// Creates a new `ClientBuilder` for an HTTP client with the given
/// configuration and transport modifiers.
///
/// # Arguments
///
/// * `config` - The configuration for the HTTP client.
/// * `transport_modifiers` - A slice of transport modifiers that can modify the
///   `ClientBuilder`.
///
/// # Returns
///
/// A `ClientBuilder` configured with the provided options, or an error if a
/// proxy URL is invalid.
#[allow(clippy::type_complexity)]
pub fn new_http_client_builder(
    config: &TransportConfig,
    transport_modifiers: &[Arc<dyn Fn(&mut ClientBuilder) + Send + Sync>],
) -> Result<ClientBuilder, Box<dyn std::error::Error + Send + Sync>> {
    let mut builder = Client::builder()
        .connect_timeout(config.connect_timeout.unwrap_or(Duration::from_secs(5)))
        .timeout(config.read_write_timeout.unwrap_or(Duration::from_secs(10)))
        .pool_idle_timeout(
            config
                .idle_connection_timeout
                .unwrap_or(Duration::from_secs(50)),
        )
        .http2_keep_alive_timeout(config.keep_alive_timeout.unwrap_or(Duration::from_secs(30)))
        .danger_accept_invalid_certs(config.insecure_skip_verify.unwrap_or(false))
        .pool_max_idle_per_host(config.max_connections.unwrap_or(100))
        .tls_version_min(to_tls_version(config.tls_min_version.as_deref()));

    if let Some(enabled) = config.enabled_redirect {
        if enabled {
            builder = builder.redirect(redirect::Policy::default());
        }
    }

    if let Some(all_proxy) = &config.all_proxy {
        builder = builder.proxy(Proxy::all(all_proxy.as_str()).map_err(|e| {
            ClientError::new(
                "InvalidConfiguration",
                &format!("invalid proxy URL {}: {}", all_proxy, e),
            )
        })?);
    } else if let Some(env_proxy) = config.use_env_proxy {
        // Only when "all_proxy" is not set
        let get_proxy_url = |env_str: &str| -> Option<String> {
            env::var(env_str.to_uppercase())
                .or_else(|_| env::var(env_str.to_lowercase()))
                .ok()
                .filter(|proxy_str| Url::parse(proxy_str).is_ok())
        };
        if env_proxy {
            if let Some(proxy_url) = get_proxy_url("all_proxy") {
                builder = builder.proxy(Proxy::all(proxy_url.as_str()).map_err(|e| {
                    ClientError::new(
                        "InvalidConfiguration",
                        &format!("invalid proxy URL {}: {}", proxy_url, e),
                    )
                })?);
            } else {
                // Only when "all_proxy" is not set
                if let Some(proxy_url) = get_proxy_url("http_proxy") {
                    builder = builder.proxy(Proxy::http(proxy_url.as_str()).map_err(|e| {
                        ClientError::new(
                            "InvalidConfiguration",
                            &format!("invalid proxy URL {}: {}", proxy_url, e),
                        )
                    })?);
                }
                if let Some(proxy_url) = get_proxy_url("https_proxy") {
                    builder = builder.proxy(Proxy::https(proxy_url.as_str()).map_err(|e| {
                        ClientError::new(
                            "InvalidConfiguration",
                            &format!("invalid proxy URL {}: {}", proxy_url, e),
                        )
                    })?);
                }
            }
        }
    }

    for modifier in transport_modifiers {
        modifier(&mut builder);
    }

    Ok(builder)
}

/// The default [`HttpTransport`], backed by reqwest.
///
/// Error responses (non-2xx) and 203 responses are buffered into memory;
/// successful responses are streamed.
pub struct ReqwestHttpTransport {
    http_client: Client,
}

impl ReqwestHttpTransport {
    /// Wraps an existing reqwest client.
    pub fn new(http_client: Client) -> Self {
        Self { http_client }
    }

    /// Builds a transport from the transport configuration.
    pub fn from_config(
        config: &TransportConfig,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let http_client = new_http_client_builder(config, &[])?.build().map_err(|e| {
            ClientError::new(
                "InvalidConfiguration",
                &format!("failed to create HTTP client: {}", e),
            )
        })?;
        Ok(Self::new(http_client))
    }
}

/// Adapts a `Send`-only stream into a `Send + Sync` stream, as required by
/// `reqwest::Body::wrap_stream`. Polling is synchronous; the mutex is never
/// held across an await point.
struct SyncStream<S>(std::sync::Mutex<S>);

impl<S: futures_util::Stream + Unpin> futures_util::Stream for SyncStream<S> {
    type Item = S::Item;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let mut inner = self.get_mut().0.lock().unwrap();
        std::pin::Pin::new(&mut *inner).poll_next(cx)
    }
}

/// Resolves the Content-Length header at the network boundary: an explicit
/// Content-Length wins; otherwise a body with a known length supplies it; an
/// unknown length leaves the header unset and the transport falls back to
/// chunked transfer encoding. The transform does not set Content-Length; it
/// is set here.
fn resolve_content_length(
    headers: &mut http::HeaderMap,
    body: Option<&Arc<dyn crate::ByteContent>>,
) {
    if headers.contains_key(http::header::CONTENT_LENGTH) {
        return;
    }
    if let Some(len) = body.and_then(|b| b.content_length()) {
        if let Ok(value) = http::HeaderValue::from_str(&len.to_string()) {
            headers.insert(http::header::CONTENT_LENGTH, value);
        }
    }
}

#[async_trait]
impl HttpTransport for ReqwestHttpTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        resolve_content_length(&mut request.headers, request.body.as_ref());
        let mut builder = self
            .http_client
            .request(request.method.clone(), request.uri.as_str())
            .headers(request.headers.clone());
        if let Some(timeout) = options.read_write_timeout {
            builder = builder.timeout(timeout);
        }
        // A fresh read cursor per attempt: replayable content re-reads from
        // the beginning on retries; the request keeps its body descriptor so
        // the retryer can inspect `is_one_shot()`.
        if let Some(content) = &request.body {
            let byte_stream = content.span_source();
            builder = builder.body(reqwest::Body::wrap_stream(SyncStream(
                std::sync::Mutex::new(byte_stream),
            )));
        }

        let response = builder.send().await?;
        let status = response.status();
        let headers = response.headers().clone();
        let request_target = request.request_target();

        let body = if !status.is_success() || status == StatusCode::NON_AUTHORITATIVE_INFORMATION {
            ResponseBody::Buffered(response.bytes().await?)
        } else {
            ResponseBody::Stream(Box::pin(
                response
                    .bytes_stream()
                    .map_err(|e| Box::new(e) as Box<dyn std::error::Error + Send + Sync>),
            ))
        };

        Ok(ResponseMessage {
            status,
            headers,
            body,
            request_target,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RequestBody;

    #[test]
    fn to_tls_version_accepts_the_known_versions() {
        assert_eq!(to_tls_version(Some("1.2")), tls::Version::TLS_1_2);
        assert_eq!(to_tls_version(Some("1.3")), tls::Version::TLS_1_3);
    }

    #[test]
    fn to_tls_version_accepts_prefixed_and_separated_spellings() {
        for value in [
            "1.3",
            "TLSv1.3",
            "tls1.3",
            "tls-1.3",
            "TLS_1_3",
            " tls.1.3 ",
        ] {
            assert_eq!(
                to_tls_version(Some(value)),
                tls::Version::TLS_1_3,
                "unexpected mapping for {value:?}"
            );
        }
    }

    #[test]
    fn to_tls_version_falls_back_to_the_default() {
        // `"1.0"` and `"1.1"` are not offered, so they must not lower the floor.
        for value in [
            None,
            Some(""),
            Some("   "),
            Some("1.0"),
            Some("1.1"),
            Some("2.0"),
            Some("ssl3"),
            Some("tls1.4"),
        ] {
            assert_eq!(
                to_tls_version(value),
                DEFAULT_TLS_MIN_VERSION,
                "unexpected mapping for {value:?}"
            );
        }
    }

    #[test]
    fn new_http_client_builder_accepts_a_tls_version_string() {
        let config = TransportConfig {
            tls_min_version: Some("TLSv1.3".to_string()),
            ..Default::default()
        };
        assert!(
            new_http_client_builder(&config, &[])
                .unwrap()
                .build()
                .is_ok()
        );
    }

    #[test]
    fn resolve_content_length_from_known_body() {
        let body = RequestBody::from_string("hello");
        let mut headers = http::HeaderMap::new();
        resolve_content_length(&mut headers, Some(&body));
        assert_eq!(headers.get(http::header::CONTENT_LENGTH).unwrap(), "5");
    }

    #[test]
    fn resolve_content_length_keeps_explicit_header() {
        let body = RequestBody::from_string("hello");
        let mut headers = http::HeaderMap::new();
        headers.insert(
            http::header::CONTENT_LENGTH,
            http::HeaderValue::from_static("99"),
        );
        resolve_content_length(&mut headers, Some(&body));
        assert_eq!(headers.get(http::header::CONTENT_LENGTH).unwrap(), "99");
    }

    #[test]
    fn resolve_content_length_unknown_body_stays_chunked() {
        let body = RequestBody::from_stream(
            crate::client::ByteStream::new(futures_util::stream::empty()),
            None,
        );
        let mut headers = http::HeaderMap::new();
        resolve_content_length(&mut headers, Some(&body));
        assert!(headers.get(http::header::CONTENT_LENGTH).is_none());
    }

    #[test]
    fn resolve_content_length_no_body() {
        let mut headers = http::HeaderMap::new();
        resolve_content_length(&mut headers, None);
        assert!(headers.get(http::header::CONTENT_LENGTH).is_none());
    }

    #[test]
    #[ignore = "cannot inspect whether the proxy is set correctly in client"]
    fn test_all_proxy() {
        // let config = TransportConfig {
        //     all_proxy: Some("http://proxy.example.com".to_string()),
        //     use_env_proxy: Some(false),
        //     ..Default::default()
        // };
        // let client = new_http_client_builder(&config,
        // &[]).build().unwrap();
    }
}
