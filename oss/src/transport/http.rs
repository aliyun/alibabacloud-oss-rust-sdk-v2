use std::env;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::TryStreamExt;
use http::StatusCode;
use reqwest::{redirect, tls, Client, ClientBuilder, Proxy};
use url::Url;

use crate::ClientError;

use super::{
    HttpTransport, RequestMessage, RequestOptions, ResponseBody, ResponseMessage, TransportConfig,
};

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
        .min_tls_version(config.tls_min_version.unwrap_or(tls::Version::TLS_1_2));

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
        // Only when config.http_proxy is not set
        let get_proxy_url = |env_str: &str| -> Option<Url> {
            env::var(env_str.to_uppercase())
                .or_else(|_| env::var(env_str.to_lowercase()))
                .ok()
                .and_then(|proxy_str| Url::parse(&proxy_str).ok())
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

#[async_trait]
impl HttpTransport for ReqwestHttpTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        // The body is shallow-copied per attempt: replayable sources clone
        // their cheap data handles; a stream shares its single-consumption
        // handle. The request keeps its body so the retryer can inspect
        // replayability.
        let body_to_send = request.body.clone();

        let mut builder = self
            .http_client
            .request(request.method.clone(), request.uri.as_str())
            .headers(request.headers.clone());
        if let Some(timeout) = options.read_write_timeout {
            builder = builder.timeout(timeout);
        }
        if let Some(content) = body_to_send {
            builder = builder.body(content.into_reqwest_body().await?);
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

    #[test]
    #[ignore = "cannot inspect whether the proxy is set correctly in client"]
    fn test_all_proxy() {
        // let config = TransportConfig {
        //     all_proxy: Some(Url::parse("http://proxy.example.com").unwrap()),
        //     use_env_proxy: Some(false),
        //     ..Default::default()
        // };
        // let client = new_http_client_builder(&config,
        // &[]).build().unwrap();
    }
}
