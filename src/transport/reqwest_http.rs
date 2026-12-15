use std::env;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::TryStreamExt;
use http::StatusCode;
use reqwest::{Client, ClientBuilder, Proxy, redirect, tls};
use url::Url;

use crate::{ClientError, TransportError, TransportErrorCode};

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

/// Applies the transport configuration to a reqwest `ClientBuilder`.
///
/// This is the implementation behind [`ReqwestHttpTransport::to_builder`], which
/// is the entry point callers use; see there for the caveats about naming a
/// reqwest type.
///
/// # Arguments
///
/// * `config` - The configuration for the HTTP client.
///
/// # Returns
///
/// A `ClientBuilder` configured with the provided options, or an error if a
/// proxy URL is invalid.
pub(crate) fn new_http_client_builder(
    config: &TransportConfig,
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

    Ok(builder)
}

/// The default [`HttpTransport`], backed by reqwest.
///
/// Error responses (non-2xx) and 203 responses are buffered into memory;
/// successful responses are streamed.
///
/// The reqwest client is built here, either straight from a [`TransportConfig`]
/// or from a builder that [`ReqwestHttpTransport::to_builder`] produced, so the
/// settings this SDK applies by default survive any extra tuning. A finished
/// `reqwest::Client` is not accepted; a caller that replaces the whole stack
/// implements [`HttpTransport`] and injects it with
/// [`crate::config::Config::with_http_transport`].
pub struct ReqwestHttpTransport {
    http_client: Client,
}

impl ReqwestHttpTransport {
    /// Builds a transport from the transport configuration.
    pub fn from_config(
        config: &TransportConfig,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::from_builder(Self::to_builder(config)?)
    }

    /// Returns a client builder with the settings from `config` applied, for
    /// callers who need what [`TransportConfig`] does not cover — a private root
    /// CA, a client identity for mTLS, a custom resolver. The connect/read
    /// timeouts, connection pool, proxy and TLS floor are already set, so
    /// whatever is added on top only overrides those. Pass the finished builder
    /// to [`ReqwestHttpTransport::from_builder`].
    ///
    /// Because the builder is a reqwest type, the caller depends on reqwest
    /// directly and has to resolve the same major version this SDK uses; which
    /// TLS setters it exposes also depends on the TLS backend features in
    /// effect.
    pub fn to_builder(
        config: &TransportConfig,
    ) -> Result<ClientBuilder, Box<dyn std::error::Error + Send + Sync>> {
        new_http_client_builder(config)
    }

    /// Builds a transport from a client builder, typically one taken from
    /// [`ReqwestHttpTransport::to_builder`] and then adjusted.
    pub fn from_builder(
        builder: ClientBuilder,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let http_client = builder.build().map_err(|e| {
            ClientError::new(
                "InvalidConfiguration",
                &format!("failed to create HTTP client: {}", e),
            )
        })?;
        Ok(Self { http_client })
    }
}

/// Sets the Content-Length header of a body that cannot state its own length: an
/// explicit header wins, otherwise a known length supplies it and an unknown one
/// leaves the header unset for chunked transfer encoding.
fn resolve_content_length(headers: &mut http::HeaderMap, body: &dyn crate::ByteContent) {
    if headers.contains_key(http::header::CONTENT_LENGTH) {
        return;
    }
    if let Some(len) = body.content_length() {
        if let Ok(value) = http::HeaderValue::from_str(&len.to_string()) {
            headers.insert(http::header::CONTENT_LENGTH, value);
        }
    }
}

/// The causes of a failure that the HTTP library only states in words.
/// The first row that matches decides.
static TEXT_ERROR_CODES: &[(&[&str], TransportErrorCode)] = &[
    (&["dns"], TransportErrorCode::DnsError),
    (&["certificate"], TransportErrorCode::CertificateError),
    (&["ssl", "tls", "handshake"], TransportErrorCode::SslError),
];

/// The lowercased text of every cause below `err`, whose head is left out because it
/// carries the URL of the request.
fn cause_chain_text(err: &(dyn std::error::Error + 'static)) -> String {
    let mut text = String::new();
    let mut cause = err.source();
    while let Some(current) = cause {
        text.push_str(&current.to_string().to_lowercase());
        text.push(' ');
        cause = current.source();
    }
    text
}

/// The kind the words of a cause chain state, or `None` when they state none.
fn code_from_text(text: &str) -> Option<TransportErrorCode> {
    TEXT_ERROR_CODES
        .iter()
        .find(|(phrases, _)| phrases.iter().any(|phrase| text.contains(phrase)))
        .map(|(_, code)| *code)
}

/// Reports what the HTTP library failed to do as a [`TransportError`] of its kind.
fn to_transport_error(err: reqwest::Error) -> TransportError {
    let code = if err.is_timeout() {
        TransportErrorCode::Timeout
    } else if err.is_connect() {
        // Read from the causes for the kinds the library cannot state: a name,
        // a certificate, a handshake.
        code_from_text(&cause_chain_text(&err)).unwrap_or(TransportErrorCode::ConnectionFailed)
    } else if err.is_decode() {
        TransportErrorCode::PartialTransfer
    } else if err.is_body() || err.is_request() {
        TransportErrorCode::SendRecvError
    } else {
        code_from_text(&cause_chain_text(&err)).unwrap_or(TransportErrorCode::Unknown)
    };

    TransportError::with_source(code, &err.to_string(), err)
}

fn boxed_transport_error(err: reqwest::Error) -> Box<dyn std::error::Error + Send + Sync> {
    Box::new(to_transport_error(err))
}

#[async_trait]
impl HttpTransport for ReqwestHttpTransport {
    async fn send(
        &self,
        request: &mut RequestMessage,
        options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        let mut builder = self
            .http_client
            .request(request.method.clone(), request.uri.as_str());
        if let Some(timeout) = options.read_write_timeout {
            builder = builder.timeout(timeout);
        }

        if let Some(content) = request.body.as_ref() {
            let data = content.as_shared_bytes();
            // hyper takes the length from a non-empty buffer's size hint; a
            // stream and an empty buffer have to state it here.
            if data.as_ref().is_none_or(|d| d.is_empty()) {
                resolve_content_length(&mut request.headers, content.as_ref());
            }
            // A buffer is replayable by reqwest; a stream gets a fresh read
            // cursor per attempt, and the request keeps the descriptor so the
            // retryer can inspect `is_one_shot()`.
            builder = builder.body(match data {
                Some(data) => reqwest::Body::from(data),
                None => reqwest::Body::wrap_stream(content.span_source()),
            });
        }

        let response = builder
            .headers(request.headers.clone())
            .send()
            .await
            .map_err(boxed_transport_error)?;
        let status = response.status();
        let headers = response.headers().clone();
        let request_target = request.request_target();

        // A HEAD response carries no content, and only a streamed request keeps
        // the body open past this call.
        let streamed = options.stream_response
            && status.is_success()
            && status != StatusCode::NON_AUTHORITATIVE_INFORMATION;
        let body = if request.method == http::Method::HEAD {
            ResponseBody::Buffered(bytes::Bytes::new())
        } else if streamed {
            ResponseBody::Stream(crate::BodyStream::new(
                response.bytes_stream().map_err(boxed_transport_error),
            ))
        } else {
            ResponseBody::Buffered(response.bytes().await.map_err(boxed_transport_error)?)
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
    fn to_builder_accepts_a_tls_version_string() {
        let config = TransportConfig {
            tls_min_version: Some("TLSv1.3".to_string()),
            ..Default::default()
        };
        assert!(
            ReqwestHttpTransport::to_builder(&config)
                .unwrap()
                .build()
                .is_ok()
        );
    }

    #[test]
    fn from_builder_accepts_a_tweaked_builder() {
        let config = TransportConfig {
            tls_min_version: Some("1.3".to_string()),
            ..Default::default()
        };
        let builder = ReqwestHttpTransport::to_builder(&config)
            .unwrap()
            .user_agent("alibabacloud-oss-rust-sdk-v2-test");
        assert!(ReqwestHttpTransport::from_builder(builder).is_ok());
    }

    #[test]
    fn from_config_rejects_an_invalid_proxy() {
        let config = TransportConfig {
            all_proxy: Some("not a proxy url".to_string()),
            ..Default::default()
        };
        let err = ReqwestHttpTransport::from_config(&config)
            .err()
            .expect("an invalid proxy is reported");
        assert!(err.to_string().contains("invalid proxy URL"));
    }

    #[test]
    fn resolve_content_length_from_known_body() {
        let body = RequestBody::from_string("hello");
        let mut headers = http::HeaderMap::new();
        resolve_content_length(&mut headers, body.as_ref());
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
        resolve_content_length(&mut headers, body.as_ref());
        assert_eq!(headers.get(http::header::CONTENT_LENGTH).unwrap(), "99");
    }

    #[test]
    fn resolve_content_length_unknown_body_stays_chunked() {
        let body =
            RequestBody::from_stream(crate::ByteStream::new(futures_util::stream::empty()), None);
        let mut headers = http::HeaderMap::new();
        resolve_content_length(&mut headers, body.as_ref());
        assert!(headers.get(http::header::CONTENT_LENGTH).is_none());
    }

    /// A cause chain shaped like the ones the HTTP library reports: the head names
    /// the call that failed, and the reason sits below it.
    #[derive(Debug)]
    struct Chain {
        text: &'static str,
        cause: Option<Box<dyn std::error::Error + Send + Sync>>,
    }

    impl std::fmt::Display for Chain {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str(self.text)
        }
    }

    impl std::error::Error for Chain {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            self.cause
                .as_ref()
                .map(|cause| &**cause as &(dyn std::error::Error + 'static))
        }
    }

    /// A chain of the given texts, the first one at the top.
    fn chain(texts: &[&'static str]) -> Chain {
        let (text, rest) = texts.split_first().expect("a chain has a head");
        Chain {
            text,
            cause: (!rest.is_empty())
                .then(|| Box::new(chain(rest)) as Box<dyn std::error::Error + Send + Sync>),
        }
    }

    /// The kind the causes of a chain state.
    fn code_of_chain(texts: &[&'static str]) -> Option<TransportErrorCode> {
        code_from_text(&cause_chain_text(&chain(texts)))
    }

    /// The causes are read, and the head is left out because it carries the URL of
    /// the request — a host name reads like a reason.
    #[test]
    fn cause_chain_text_joins_the_causes_below_the_head() {
        let text = cause_chain_text(&chain(&[
            "error sending request for url (https://dns-error.oss-cn-hangzhou.aliyuncs.com/key)",
            "client error (Connect)",
            "invalid peer certificate: UnknownIssuer",
        ]));
        assert!(
            text.contains("client error (connect)"),
            "unexpected text: {text}"
        );
        assert!(
            text.contains("invalid peer certificate: unknownissuer"),
            "unexpected text: {text}"
        );
        assert!(!text.contains("aliyuncs"), "unexpected text: {text}");
    }

    #[test]
    fn a_name_that_does_not_resolve_reads_as_a_dns_error() {
        for reason in ["dns error", "error resolving DNS"] {
            assert_eq!(
                code_of_chain(&["error sending request for url (http://x/key)", reason]),
                Some(TransportErrorCode::DnsError),
                "unexpected reading of {reason:?}"
            );
        }
    }

    /// The first two texts were read off a handshake with a server whose certificate
    /// was self-signed and one whose certificate had run out its dates.
    #[test]
    fn a_refused_certificate_reads_as_a_certificate_error() {
        for reason in [
            "invalid peer certificate: UnknownIssuer",
            "invalid peer certificate: certificate expired: verification time 1797330343 (UNIX), but certificate is not valid after 1577923200 (219407143 seconds ago)",
            "peer sent no certificates",
        ] {
            assert_eq!(
                code_of_chain(&["error sending request for url (https://x/key)", reason]),
                Some(TransportErrorCode::CertificateError),
                "unexpected reading of {reason:?}"
            );
        }
    }

    #[test]
    fn a_failed_handshake_reads_as_an_ssl_error() {
        for reason in [
            "received fatal alert: HandshakeFailure",
            "handshake not complete",
            "received unexpected handshake message: got Alert when expecting ClientHello",
        ] {
            assert_eq!(
                code_of_chain(&["error sending request for url (https://x/key)", reason]),
                Some(TransportErrorCode::SslError),
                "unexpected reading of {reason:?}"
            );
        }
    }

    /// Words that state no reason name no kind, which leaves the kind to be read
    /// from the failure itself.
    #[test]
    fn words_that_state_no_reason_name_no_kind() {
        assert_eq!(
            code_of_chain(&[
                "error sending request for url (http://x/key)",
                "connection closed before message completed"
            ]),
            None
        );
        // The head is not read, whatever it says.
        assert_eq!(code_of_chain(&["dns error"]), None);
        assert_eq!(code_from_text(""), None);
    }

    /// A bodyless request carries no Content-Length.
    #[tokio::test]
    async fn send_leaves_a_bodyless_request_without_a_length() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("GET", "/key")
            .match_header("content-length", mockito::Matcher::Missing)
            .with_status(200)
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        route.assert();
    }

    /// RequestOptions that hands the response body out as a stream.
    fn streamed_options() -> RequestOptions {
        RequestOptions {
            stream_response: true,
            ..Default::default()
        }
    }

    /// The default reads the body here and returns buffered bytes.
    #[tokio::test]
    async fn send_buffers_a_body_by_default() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("GET", "/key")
            .with_status(200)
            .with_body("hello")
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        match response.body {
            ResponseBody::Buffered(bytes) => assert_eq!(bytes, bytes::Bytes::from("hello")),
            ResponseBody::Stream(_) => panic!("the body was streamed"),
        }
        route.assert();
    }

    /// A streamed request returns the body as a stream.
    #[tokio::test]
    async fn send_streams_a_body_when_asked() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("GET", "/key")
            .with_status(200)
            .with_body("hello")
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the request is sent");
        assert!(matches!(response.body, ResponseBody::Stream(_)));
        route.assert();
    }

    /// An error response and a 203 response are buffered whatever the request
    /// asked for.
    #[tokio::test]
    async fn send_buffers_a_body_that_is_not_the_resource() {
        for status in [500usize, 203] {
            let mut server = mockito::Server::new_async().await;
            let route = server
                .mock("GET", "/key")
                .with_status(status)
                .with_body("payload")
                .expect(1)
                .create_async()
                .await;

            let transport = ReqwestHttpTransport::from_config(&Default::default())
                .expect("transport from the default config");
            let mut request =
                RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

            let response = transport
                .send(&mut request, &streamed_options())
                .await
                .expect("the request is sent");
            match response.body {
                ResponseBody::Buffered(bytes) => assert_eq!(bytes, bytes::Bytes::from("payload")),
                ResponseBody::Stream(_) => panic!("the {status} body was streamed"),
            }
            route.assert();
        }
    }

    /// A HEAD response body is completed by the transport, not streamed.
    #[tokio::test]
    async fn send_completes_a_head_response_without_a_body() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("HEAD", "/key")
            .with_status(200)
            .with_header("content-length", "37")
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::HEAD, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        match response.body {
            ResponseBody::Buffered(bytes) => assert!(bytes.is_empty()),
            ResponseBody::Stream(_) => panic!("a HEAD body was streamed"),
        }
        route.assert();
    }

    /// Reads once, waiting up to `timeout` for the peer to release the
    /// connection. `Ok(0)` is a clean close, `Ok(n)` is leftover data, and
    /// `Err(TimedOut)` means the connection stayed open.
    fn probe_release(
        mut socket: &std::net::TcpStream,
        timeout: Duration,
    ) -> std::io::Result<usize> {
        use std::io::{ErrorKind, Read};
        use std::time::Instant;

        let deadline = Instant::now() + timeout;
        let mut probe = [0u8; 8];
        loop {
            match socket.read(&mut probe) {
                Ok(n) => return Ok(n),
                Err(error)
                    if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) =>
                {
                    if Instant::now() >= deadline {
                        return Err(ErrorKind::TimedOut.into());
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Releasing a partially read body — by `close` or by drop — closes the
    /// connection instead of returning it to the pool.
    #[tokio::test(flavor = "multi_thread")]
    async fn releasing_a_partial_body_closes_the_connection() {
        use futures_util::StreamExt;
        use std::io::{ErrorKind, Read, Write};
        use std::net::TcpListener;
        use std::time::Duration;

        for close_first in [true, false] {
            let label = if close_first { "close" } else { "drop" };
            let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
            let addr = listener.local_addr().expect("listener address");
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().expect("accepted connection");
                // Read the request head to its end.
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    socket
                        .read_exact(&mut byte)
                        .expect("the end of the request head");
                    head.push(byte[0]);
                }
                socket
                    .write_all(
                        b"HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\
                          content-length: 2097152\r\n\r\n",
                    )
                    .expect("the response head");
                socket.flush().ok();
                // More body than a socket buffer holds.
                socket.write_all(&vec![b'x'; 2 * 1024 * 1024]).ok();
                socket
                    .set_nonblocking(true)
                    .expect("nonblocking probe mode");
                match probe_release(&socket, Duration::from_secs(5)) {
                    Ok(0) => {}
                    Ok(n) => panic!("{label} left {n} bytes to read on the connection"),
                    Err(e) if e.kind() == ErrorKind::TimedOut => {
                        panic!("the connection stayed open after the {label}");
                    }
                    // A reset counts as a release too.
                    Err(_) => {}
                }
            });

            let transport = ReqwestHttpTransport::from_config(&Default::default())
                .expect("transport from the default config");
            let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
            let mut response = transport
                .send(&mut request, &streamed_options())
                .await
                .expect("the request is sent");

            let mut body = response
                .into_body_stream()
                .expect("a streamed success body is handed out");
            let chunk = body
                .next()
                .await
                .expect("the first chunk")
                .expect("the first chunk reads");
            assert!(!chunk.is_empty(), "{label} read no body");
            if close_first {
                body.close();
            }
            drop(body);

            server.join().expect("the server sees the release");
        }
    }

    /// Clearing the body of an operation output that was never read releases
    /// the connection, and the rest of the output stays usable.
    #[tokio::test(flavor = "multi_thread")]
    async fn dropping_an_unread_output_body_releases_the_connection() {
        use std::io::{ErrorKind, Read, Write};
        use std::net::TcpListener;
        use std::time::Duration;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head to its end.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\
                      content-length: 2097152\r\n\r\n",
                )
                .expect("the response head");
            socket.flush().ok();
            // More body than a socket buffer holds.
            socket.write_all(&vec![b'x'; 2 * 1024 * 1024]).ok();
            socket
                .set_nonblocking(true)
                .expect("nonblocking probe mode");
            match probe_release(&socket, Duration::from_secs(5)) {
                Ok(0) => {}
                Ok(n) => panic!("the unread body left {n} bytes to read"),
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    panic!("the connection stayed open after the unread body");
                }
                // A reset counts as a release too.
                Err(_) => {}
            }
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the request is sent");
        assert!(matches!(response.body, ResponseBody::Stream(_)));

        let mut output = crate::OperationOutput {
            status: i32::from(response.status.as_u16()),
            body: response.body,
            ..Default::default()
        };
        assert!(output.body.is_stream());
        output.body = ResponseBody::default();

        // The output itself is still in scope and readable.
        assert_eq!(output.status, 200);
        server.join().expect("the server sees the release");
    }

    /// A body that fails to decode releases the connection; the error is
    /// returned instead of a response.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_failed_body_read_closes_the_connection() {
        use std::io::{ErrorKind, Read, Write};
        use std::net::TcpListener;
        use std::time::Duration;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head to its end.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            // A chunk size that is not hexadecimal ends the body in error.
            socket
                .write_all(
                    b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n\
                      nothex\r\n",
                )
                .expect("the response head");
            socket.flush().ok();
            socket
                .set_nonblocking(true)
                .expect("nonblocking probe mode");
            match probe_release(&socket, Duration::from_secs(5)) {
                Ok(0) => {}
                Ok(n) => panic!("{n} bytes were read after the failed body"),
                Err(e) if e.kind() == ErrorKind::TimedOut => {
                    panic!("the connection stayed open after the failed body");
                }
                // A reset counts as a release too.
                Err(_) => {}
            }
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));

        let err = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect_err("the body fails to decode");
        assert!(
            err.to_string().contains("error decoding response body"),
            "unexpected error: {err}"
        );

        server.join().expect("the server sees the release");
    }

    /// The kind the transport reported, with the text it reported it under.
    fn transport_error(
        err: Box<dyn std::error::Error + Send + Sync>,
    ) -> (TransportErrorCode, String) {
        let error = err
            .downcast_ref::<crate::TransportError>()
            .expect("a failure of the transport, not of the caller");
        (error.code(), error.message().to_string())
    }

    /// A port nobody listens on is reported as a failure to connect.
    #[tokio::test]
    async fn a_refused_connection_is_reported_as_a_connection_failure() {
        // Bound and then closed, so the port answers a connection with a reset.
        let addr = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("loopback listener");
            listener.local_addr().expect("listener address")
        };

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));

        let err = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect_err("nothing listens on the port");
        let (code, text) = transport_error(err);
        assert_eq!(
            code,
            TransportErrorCode::ConnectionFailed,
            "reported as: {text}"
        );
    }

    /// A connection that is never answered is reported as a timeout, though the
    /// library words it as a failure to send the request.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_request_left_unanswered_is_reported_as_a_timeout() {
        use std::net::TcpListener;
        use std::time::Duration;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            // Accepted and held open without an answer for longer than the timeout.
            let (socket, _) = listener.accept().expect("accepted connection");
            std::thread::sleep(Duration::from_secs(3));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));

        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    read_write_timeout: Some(Duration::from_millis(200)),
                    ..Default::default()
                },
            )
            .await
            .expect_err("the request is never answered");
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        server.join().expect("the server held the connection");
    }

    /// A body that stops short of the length the response states is reported as a
    /// partial transfer.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_body_short_of_its_length_is_reported_as_a_partial_transfer() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head to its end.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            // Three of the hundred bytes the response promises, then the close.
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nabc")
                .expect("the response head");
            socket.flush().ok();
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));

        let err = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect_err("the body never arrives whole");
        let (code, text) = transport_error(err);
        assert_eq!(
            code,
            TransportErrorCode::PartialTransfer,
            "reported as: {text}"
        );
        server.join().expect("the server saw the request");
    }

    /// A body handed out as a stream keeps the same reading when it fails.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_body_that_stops_short_keeps_the_kind() {
        use futures_util::StreamExt;
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head to its end.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            // A chunk that ends before its own size is filled.
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nabc")
                .expect("the response head");
            socket.flush().ok();
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the response head arrives");
        let ResponseBody::Stream(mut stream) = response.body else {
            panic!("the body was not streamed");
        };

        let mut failure = None;
        while let Some(item) = stream.next().await {
            if let Err(err) = item {
                failure = Some(err);
                break;
            }
        }
        let (code, text) = transport_error(failure.expect("the stream fails"));
        assert_eq!(
            code,
            TransportErrorCode::PartialTransfer,
            "reported as: {text}"
        );
        server.join().expect("the server saw the request");
    }

    /// A host that no resolver answers is reported as a name failure, which the
    /// library only states in words.
    #[tokio::test]
    async fn a_host_that_does_not_resolve_is_reported_as_a_dns_error() {
        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        // `.invalid` is reserved and never resolves (RFC 6761).
        let mut request = RequestMessage::new(
            http::Method::GET,
            "http://alibabacloud-oss-rust-sdk.invalid/key".to_string(),
        );

        let err = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect_err("the name does not resolve");
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::DnsError, "reported as: {text}");
    }

    /// A buffer goes out whole, with a length this code never set.
    #[tokio::test]
    async fn send_delivers_shared_bytes_as_one_body() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("PUT", "/key")
            .match_body("hello")
            .match_header("content-length", "5")
            .with_status(200)
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("{}/key", server.url()));
        request.body = Some(RequestBody::from_string("hello"));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        route.assert();
    }

    /// An empty buffer must still state its length: hyper sends none, and OSS
    /// answers a zero-byte put with 411 MissingContentLength.
    #[tokio::test]
    async fn send_states_the_length_of_an_empty_body() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("PUT", "/key")
            .match_header("content-length", "0")
            .with_status(200)
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("{}/key", server.url()));
        request.body = Some(RequestBody::empty());

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        route.assert();
    }

    /// A stream of known length carries the header set above.
    #[tokio::test]
    async fn send_delivers_a_streamed_body() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("PUT", "/key")
            .match_body("abcdef")
            .match_header("content-length", "6")
            .with_status(200)
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("{}/key", server.url()));
        request.body = Some(RequestBody::from_stream(
            crate::ByteStream::new(futures_util::stream::iter([
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from_static(
                    b"abc",
                )),
                Ok(bytes::Bytes::from_static(b"def")),
            ])),
            Some(6),
        ));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        route.assert();
    }

    /// A stream of unknown length leaves the header unset and is sent chunked.
    #[tokio::test]
    async fn send_streams_a_body_of_unknown_length_as_chunked() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("PUT", "/key")
            .match_body("abcdef")
            .match_header("transfer-encoding", "chunked")
            .match_header("content-length", mockito::Matcher::Missing)
            .with_status(200)
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("{}/key", server.url()));
        request.body = Some(RequestBody::from_stream(
            crate::ByteStream::new(futures_util::stream::iter([
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from_static(
                    b"abc",
                )),
                Ok(bytes::Bytes::from_static(b"def")),
            ])),
            None,
        ));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        route.assert();
    }

    #[test]
    #[ignore = "cannot inspect whether the proxy is set correctly in client"]
    fn test_all_proxy() {
        // let config = TransportConfig {
        //     all_proxy: Some("http://proxy.example.com".to_string()),
        //     use_env_proxy: Some(false),
        //     ..Default::default()
        // };
        // let client = ReqwestHttpTransport::to_builder(&config)?.build().unwrap();
    }
}
