use std::env;
use std::time::Duration;

use async_trait::async_trait;
use futures_util::TryStreamExt;
use http::StatusCode;
use reqwest::{Client, ClientBuilder, Proxy, redirect, tls};
use url::Url;

use crate::utils::clock;
use crate::{ClientError, TransportError, TransportErrorCode};

use super::budget::{ReadBudget, WriteBudget, WriteProgress, head_stalled, read_stalled};
use super::{
    DEFAULT_CONNECT_TIMEOUT, DEFAULT_IDLE_CONNECTION_TIMEOUT, DEFAULT_KEEP_ALIVE_TIMEOUT,
    DEFAULT_MAX_CONNECTIONS, DEFAULT_READ_WRITE_TIMEOUT, DEFAULT_TIMEOUT, HttpTransport,
    RequestMessage, RequestOptions, ResponseBody, ResponseMessage, TransportConfig,
};

/// The largest streamed response body that is read inside the send instead of
/// being handed over open, under one read/write budget.
const SMALL_BODY_BYTES: usize = 64 * 1024;

/// The TLS version required when the configured value is absent or cannot be
/// recognized.
const DEFAULT_TLS_MIN_VERSION: tls::Version = tls::Version::TLS_1_2;

/// Maps the configured TLS version string onto the transport's TLS version,
/// accepting only `"1.2"` and `"1.3"`.
///
/// Comparison is case-insensitive, `_` and `-` read as `.`, and a leading `tlsv` or
/// `tls` is dropped: `"1.3"`, `"TLSv1.3"`, `"tls-1.3"` and `"TLS_1_3"` all select TLS
/// 1.3. Anything else — an empty string and `None` included — falls back to
/// [`DEFAULT_TLS_MIN_VERSION`], keeping a working client and a floor of TLS 1.2. TLS
/// 1.0 and 1.1 are deprecated by RFC 8996.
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
    let keep_alive_timeout = config
        .keep_alive_timeout
        .unwrap_or(DEFAULT_KEEP_ALIVE_TIMEOUT);
    // The client carries what one connection needs: the connect timeout, the pool,
    // the proxy and the TLS floor. Connections speak HTTP/1.1, one request at a time,
    // and `keep_alive_timeout` is both the idle time before the first `SO_KEEPALIVE`
    // probe and the interval between probes. The clocks a transfer is judged by are
    // named by that transfer, reaching the chunks a single send reads.
    let mut builder = Client::builder()
        .http1_only()
        .connect_timeout(config.connect_timeout.unwrap_or(DEFAULT_CONNECT_TIMEOUT))
        .pool_idle_timeout(
            config
                .idle_connection_timeout
                .unwrap_or(DEFAULT_IDLE_CONNECTION_TIMEOUT),
        )
        .tcp_keepalive(keep_alive_timeout)
        .tcp_keepalive_interval(keep_alive_timeout)
        .danger_accept_invalid_certs(config.insecure_skip_verify.unwrap_or(false))
        .pool_max_idle_per_host(config.max_connections.unwrap_or(DEFAULT_MAX_CONNECTIONS))
        .tls_version_min(to_tls_version(config.tls_min_version.as_deref()));

    // reqwest follows redirects up to ten hops unless it is told otherwise, and the
    // configuration defaults to not following them.
    builder = match config.enabled_redirect {
        Some(true) => builder.redirect(redirect::Policy::default()),
        _ => builder.redirect(redirect::Policy::none()),
    };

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
        } else {
            // reqwest reads a proxy out of the environment unless it is turned off
            // here.
            builder = builder.no_proxy();
        }
    }

    Ok(builder)
}

/// The default [`HttpTransport`], backed by reqwest.
///
/// Error responses (non-2xx) and 203 responses are buffered into memory;
/// successful responses are streamed.
///
/// The reqwest client is built here, either straight from a [`TransportConfig`] or
/// from a builder that [`ReqwestHttpTransport::to_builder`] produced, keeping the
/// settings this SDK applies by default under any extra tuning. A finished
/// `reqwest::Client` is not accepted; a caller that replaces the whole stack
/// implements [`HttpTransport`] and injects it with
/// [`crate::config::Config::with_http_transport`].
pub struct ReqwestHttpTransport {
    http_client: Client,
    // The budgets a send falls back to. A transport built from a tuned builder runs
    // on the SDK defaults.
    read_write_timeout: Duration,
    timeout: Duration,
}

impl ReqwestHttpTransport {
    /// Builds a transport from the transport configuration.
    pub fn from_config(
        config: &TransportConfig,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::build(config, Self::to_builder(config)?)
    }

    /// Returns a client builder with the settings from `config` applied, for callers
    /// who need what [`TransportConfig`] does not cover — a private root CA, a client
    /// identity for mTLS, a custom resolver. The connect timeout, connection pool,
    /// proxy and TLS floor are already set: whatever is added on top overrides those.
    /// Pass the finished builder to [`ReqwestHttpTransport::from_builder`].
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
    /// [`ReqwestHttpTransport::to_builder`] and then adjusted. The budgets a send is
    /// judged by are the SDK defaults, named on the request in place of a span set on
    /// the builder. Use [`TransportConfig::timeout`] and
    /// [`TransportConfig::read_write_timeout`] through
    /// [`ReqwestHttpTransport::from_config`] to change them.
    pub fn from_builder(
        builder: ClientBuilder,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::build(&TransportConfig::default(), builder)
    }

    fn build(
        config: &TransportConfig,
        builder: ClientBuilder,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let http_client = builder.build().map_err(|e| {
            ClientError::new(
                "InvalidConfiguration",
                &format!("failed to create HTTP client: {}", e),
            )
        })?;
        Ok(Self {
            read_write_timeout: config
                .read_write_timeout
                .unwrap_or(DEFAULT_READ_WRITE_TIMEOUT),
            timeout: config.timeout.unwrap_or(DEFAULT_TIMEOUT),
            http_client,
        })
    }
}

/// Sets the Content-Length header of a body that cannot state its own length. An
/// explicit header wins, a known length supplies one, and an unknown one leaves the
/// header unset for chunked transfer encoding.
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

/// Whether the response states a body length of [`SMALL_BODY_BYTES`] or less. A
/// response stating no length, or one unreadable as a number, is not small.
fn is_small_body(headers: &http::HeaderMap) -> bool {
    headers
        .get(http::header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<usize>().ok())
        .is_some_and(|length| length <= SMALL_BODY_BYTES)
}

/// The causes of a failure that the HTTP library only states in words.
/// The first row that matches decides.
static TEXT_ERROR_CODES: &[(&[&str], TransportErrorCode)] = &[
    (&["dns"], TransportErrorCode::DnsError),
    (&["certificate"], TransportErrorCode::CertificateError),
    (&["ssl", "tls", "handshake"], TransportErrorCode::SslError),
];

/// The lowercased text of every cause below `err`, minus its head, which carries the
/// URL of the request.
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
        // Two clocks judge a send: the span from its send to its last byte, and the
        // budget one stretch takes with no chunk moving. The span goes on the request.
        let budget = options
            .read_write_timeout
            .unwrap_or(self.read_write_timeout);
        let span = options.timeout.unwrap_or(self.timeout);
        // A budget at the top of the range names no stall clock of its own: the send
        // runs on its span alone.
        let timeout_only = budget == Duration::MAX;
        // A send that streams neither way reads its body here, under one deadline of
        // budget and span alike. A send that streams carries the span and keeps a
        // budget here for each phase it reads.
        let one_deadline = !options.stream_request && !options.stream_response;
        let deadline = if one_deadline { budget.min(span) } else { span };
        let mut builder = self
            .http_client
            .request(request.method.clone(), request.uri.as_str())
            .timeout(deadline);

        // An upload is watched for a stall, and one budget past its last chunk is the
        // wait for its head. The length the body states tells which phase a cut was in.
        let progress = (options.stream_request && !timeout_only).then(|| {
            WriteProgress::new(
                budget,
                request
                    .body
                    .as_ref()
                    .and_then(|content| content.content_length()),
            )
        });
        if let Some(content) = request.body.as_ref() {
            let data = content.as_shared_bytes();
            // Only a whole buffer lets hyper read the length off its size hint. A
            // stream, an empty buffer and a watched body state it here.
            if progress.is_some() || data.as_ref().is_none_or(|d| d.is_empty()) {
                resolve_content_length(&mut request.headers, content.as_ref());
            }
            // A buffer is replayable by reqwest; a stream gets a fresh read cursor per
            // attempt, and the request keeps the descriptor for the retryer to inspect
            // `is_one_shot()`. A watched upload is a stream even over a buffer: only
            // the chunks it hands over move the clock.
            builder = builder.body(match (data, progress.clone()) {
                (Some(data), None) => reqwest::Body::from(data),
                (None, None) => reqwest::Body::wrap_stream(content.span_source()),
                (_, Some(progress)) => {
                    reqwest::Body::wrap_stream(WriteBudget::new(content.span_source(), progress))
                }
            });
        }

        // The headers go on last: the body above can add a length to them.
        let builder = builder.headers(request.headers.clone());
        let response = match progress {
            Some(progress) => tokio::select! {
                result = builder.send() => result.map_err(boxed_transport_error)?,
                _ = progress.watch() => return Err(progress.stalled()),
            },
            None if one_deadline || timeout_only => {
                builder.send().await.map_err(boxed_transport_error)?
            }
            None => {
                // A send that hands its body out names the span over the whole of it:
                // the wait for the head keeps its own budget. An upload keeps its watch
                // over the chunks instead.
                clock::timeout(budget, builder.send())
                    .await
                    .ok_or_else(|| head_stalled(budget))?
                    .map_err(boxed_transport_error)?
            }
        };
        let status = response.status();
        let headers = response.headers().clone();
        let request_target = request.request_target();

        // A HEAD response carries no content. A success keeps the body open past
        // this call only when it states a length above the small-body threshold.
        let streamed = options.stream_response
            && status.is_success()
            && status != StatusCode::NON_AUTHORITATIVE_INFORMATION;
        let body = if request.method == http::Method::HEAD {
            ResponseBody::Buffered(bytes::Bytes::new())
        } else if streamed && !is_small_body(&headers) {
            // A body that leaves with the response is read by the caller: the span runs
            // to its last byte, and the budget here restarts at every chunk that lands.
            let chunks = response.bytes_stream().map_err(boxed_transport_error);
            ResponseBody::Stream(if timeout_only {
                crate::BodyStream::new(chunks)
            } else {
                crate::BodyStream::new(ReadBudget::new(chunks, budget))
            })
        } else if one_deadline || timeout_only {
            // The deadline this send carries runs to its last byte: no clock here.
            ResponseBody::Buffered(response.bytes().await.map_err(boxed_transport_error)?)
        } else {
            // The span of a send that streams bounds the whole of it: a body read here
            // is judged by one budget.
            ResponseBody::Buffered(
                clock::timeout(budget, response.bytes())
                    .await
                    .ok_or_else(|| read_stalled(budget))?
                    .map_err(boxed_transport_error)?,
            )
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
    use std::time::Duration;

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
        // `"1.0"` and `"1.1"` are not offered: they must not lower the floor.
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

    /// A length at or below the threshold names a small body.
    #[test]
    fn is_small_body_within_the_threshold() {
        let threshold = SMALL_BODY_BYTES.to_string();
        for length in ["0", "100", threshold.as_str()] {
            let mut headers = http::HeaderMap::new();
            headers.insert(
                http::header::CONTENT_LENGTH,
                http::HeaderValue::from_str(length).expect("a header value"),
            );
            assert!(is_small_body(&headers), "{length} read as a large body");
        }
    }

    /// A length one byte above the threshold does not.
    #[test]
    fn is_small_body_above_the_threshold() {
        let above = (SMALL_BODY_BYTES + 1).to_string();
        let mut headers = http::HeaderMap::new();
        headers.insert(
            http::header::CONTENT_LENGTH,
            http::HeaderValue::from_str(&above).expect("a header value"),
        );
        assert!(!is_small_body(&headers), "{above} read as a small body");
    }

    /// A response that states no length is not a small body.
    #[test]
    fn is_small_body_needs_a_stated_length() {
        assert!(!is_small_body(&http::HeaderMap::new()));
    }

    /// A length that cannot be read as a number is not a small body.
    #[test]
    fn is_small_body_of_an_unreadable_length() {
        for length in ["", "-1", "1.5", "abc", "18446744073709551616"] {
            let mut headers = http::HeaderMap::new();
            headers.insert(
                http::header::CONTENT_LENGTH,
                http::HeaderValue::from_str(length).expect("a header value"),
            );
            assert!(!is_small_body(&headers), "{length:?} read as a length");
        }
        let mut headers = http::HeaderMap::new();
        headers.insert(
            http::header::CONTENT_LENGTH,
            http::HeaderValue::from_bytes(&[0xff]).expect("a raw header value"),
        );
        assert!(!is_small_body(&headers));
    }

    /// A cause chain shaped like the ones the HTTP library reports: the head names the
    /// call that failed, and the reason sits below it.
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

    /// The causes are read, and the head is left out: it carries the URL of the
    /// request, which reads like a reason.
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

    /// Words that state no reason name no kind, leaving it to the failure itself.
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

    /// A streamed request whose body states a length above the threshold returns
    /// the body as a stream.
    #[tokio::test]
    async fn send_streams_a_body_when_asked() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("GET", "/key")
            .with_status(200)
            .with_body(vec![b'a'; SMALL_BODY_BYTES + 1])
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
        // Bound and then closed: the port answers a connection with a reset.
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

    /// A body that stops arriving after its response head is read is cut by the
    /// same timeout that covered the wait for that head.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_buffered_body_that_stops_mid_transfer_is_a_timeout() {
        use std::io::{Read, Write};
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
            // Three of the hundred bytes the response promises, the socket left
            // open and silent.
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nabc")
                .expect("the response head");
            socket.flush().ok();
            std::thread::sleep(Duration::from_millis(600));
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
            .expect_err("the body stops arriving");
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        server.join().expect("the server held the connection");
    }

    /// A streamed request whose body states a length of [`SMALL_BODY_BYTES`] or
    /// less is read inside the send, under one read/write budget.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_small_body_is_buffered_by_a_streamed_request() {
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
            let body = vec![b'a'; SMALL_BODY_BYTES];
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 65536\r\n\r\n")
                .expect("the response head");
            socket.write_all(&body).expect("the whole body");
            socket.flush().ok();
            body.len()
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));

        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the body is read here");
        match response.body {
            ResponseBody::Buffered(bytes) => assert_eq!(bytes.len(), SMALL_BODY_BYTES),
            ResponseBody::Stream(_) => panic!("the body was streamed"),
        }
        assert_eq!(
            server.join().expect("the server saw the request"),
            SMALL_BODY_BYTES
        );
    }

    /// A body one byte above [`SMALL_BODY_BYTES`] leaves the send open as a stream.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_body_above_the_threshold_stays_streamed() {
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
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 65537\r\n\r\n")
                .expect("the response head");
            socket
                .write_all(&vec![b'a'; SMALL_BODY_BYTES + 1])
                .expect("the whole body");
            socket.flush().ok();
            // The body leaves open: the connection stays with it.
            std::thread::sleep(Duration::from_millis(300));
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));

        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the response head arrives");
        assert!(matches!(response.body, ResponseBody::Stream(_)));
        server.join().expect("the server saw the request");
    }

    /// A small body that stops arriving is cut by one budget inside the send, and
    /// the failure leaves as a transport error.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_small_body_that_stops_arriving_is_cut_inside_the_send() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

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
            // Three bytes of a body that states 100, then silence on an open socket.
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nabc")
                .expect("the response head");
            socket.flush().ok();
            std::thread::sleep(Duration::from_millis(600));
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();

        let err = transport
            .send(&mut request, &streamed_options())
            .await
            .expect_err("the body stops arriving");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(500),
            "the read was not cut by one budget: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// A body whose length the response does not state leaves the send open as a
    /// stream.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_body_of_unstated_length_stays_streamed() {
        use futures_util::StreamExt;
        use std::io::{Read, Write};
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
            // A chunked response states no length for the threshold to read.
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n3\r\nabc\r\n")
                .expect("the response head");
            socket.flush().ok();
            std::thread::sleep(Duration::from_millis(300));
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
        let first = stream.next().await.expect("a chunk").expect("a read");
        assert_eq!(first.len(), 3, "the body left the send open");
        drop(stream);
        server.join().expect("the server saw the request");
    }

    /// A body that states a length of zero is read here and comes back empty.
    #[tokio::test]
    async fn a_body_of_zero_length_comes_back_empty() {
        let mut server = mockito::Server::new_async().await;
        let route = server
            .mock("GET", "/key")
            .with_status(200)
            .with_body("")
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the body is read here");
        match response.body {
            ResponseBody::Buffered(bytes) => assert!(bytes.is_empty()),
            ResponseBody::Stream(_) => panic!("the body was streamed"),
        }
        route.assert();
    }

    /// A streamed read is judged by the read/write budget as an idle window: chunks
    /// that keep arriving are handed over long past one budget.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_read_is_judged_as_an_idle_window() {
        use futures_util::StreamExt;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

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
            // The body states a length above the small-body threshold.
            let chunk = vec![b'a'; 64 * 1024];
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2097152\r\n\r\n")
                .expect("the response head");
            socket.write_all(&chunk).expect("a first chunk");
            socket.flush().ok();
            // Three more chunks, the whole run outlasting one budget while each gap
            // stays well inside one idle window.
            for _ in 0..3 {
                std::thread::sleep(Duration::from_millis(400));
                socket.write_all(&chunk).expect("a further chunk");
                socket.flush().ok();
            }
            // The close arrives with the body short of the length it states,
            // inside the window one read is given.
            std::thread::sleep(Duration::from_millis(100));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(3000)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let response = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_response: true,
                    // The chunks of the paced body land at 0, 400, 800 and 1200ms, and
                    // the close follows at around 1300ms.
                    read_write_timeout: Some(Duration::from_millis(1000)),
                    ..Default::default()
                },
            )
            .await
            .expect("the response head arrives");
        let ResponseBody::Stream(mut stream) = response.body else {
            panic!("the body was not streamed");
        };

        let mut chunks = 0;
        let mut failure = None;
        while let Some(item) = stream.next().await {
            match item {
                Ok(_) => chunks += 1,
                Err(err) => {
                    failure = Some(err);
                    break;
                }
            }
        }
        let elapsed = started.elapsed();
        let (code, text) = transport_error(failure.expect("the body stops short"));
        assert_eq!(
            code,
            TransportErrorCode::PartialTransfer,
            "reported as: {text}"
        );
        assert!(chunks >= 3, "the chunks past one budget went unread");
        assert!(
            elapsed > Duration::from_millis(1200),
            "the reads were cut at one budget: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_millis(2000),
            "the close was read at once: {elapsed:?}"
        );
        server.join().expect("the server saw the request");
    }

    /// The read/write budget restarts at every chunk that arrives: a body whose chunks
    /// keep coming outlives several budgets.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_body_is_cut_only_when_chunks_stop_arriving() {
        use futures_util::StreamExt;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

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
            // The body states a length above the small-body threshold.
            let chunk = vec![b'a'; 64 * 1024];
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2097152\r\n\r\n")
                .expect("the response head");
            socket.write_all(&chunk).expect("a first chunk");
            socket.flush().ok();
            // A second chunk inside the window one read is given, then silence for
            // longer than that window.
            std::thread::sleep(Duration::from_millis(100));
            socket.write_all(&chunk).expect("a second chunk");
            socket.flush().ok();
            std::thread::sleep(Duration::from_millis(800));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the response head arrives");
        let ResponseBody::Stream(mut stream) = response.body else {
            panic!("the body was not streamed");
        };

        let mut chunks = 0;
        let mut failure = None;
        while let Some(item) = stream.next().await {
            match item {
                Ok(_) => chunks += 1,
                Err(err) => {
                    failure = Some(err);
                    break;
                }
            }
        }
        let elapsed = started.elapsed();
        let (code, text) = transport_error(failure.expect("the stream fails"));
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("no response body chunk arriving"),
            "reported as: {text}"
        );
        assert!(chunks >= 2, "the second chunk was never read: {chunks}");
        assert!(
            elapsed > Duration::from_millis(250),
            "the body was cut at one budget: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(1),
            "the stalled read was cut: {elapsed:?}"
        );
        server.join().expect("the server saw the request");
    }

    /// The span a send runs under reaches the body it hands out: chunks stop being
    /// read once the span is spent.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_body_is_cut_at_the_span_of_its_send() {
        use futures_util::StreamExt;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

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
            let chunk = vec![b'a'; 64 * 1024];
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 196608\r\n\r\n")
                .expect("the response head");
            // Three chunks, 200ms apart: the body would be over at 400ms.
            for _ in 0..3 {
                socket.write_all(&chunk).ok();
                socket.flush().ok();
                std::thread::sleep(Duration::from_millis(200));
            }
        });

        // A span shorter than the transfer, a budget longer than any gap.
        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(500)),
            timeout: Some(Duration::from_millis(250)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let response = transport
            .send(&mut request, &streamed_options())
            .await
            .expect("the head arrives inside the span");
        let ResponseBody::Stream(mut stream) = response.body else {
            panic!("the body was not streamed");
        };

        let mut read = 0;
        let mut failure = None;
        while let Some(item) = stream.next().await {
            match item {
                Ok(chunk) => read += chunk.len(),
                Err(err) => {
                    failure = Some(err);
                    break;
                }
            }
        }
        let elapsed = started.elapsed();
        let (code, text) = transport_error(failure.expect("the body ends at the span"));
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            read < 3 * 64 * 1024,
            "the whole body arrived past the span: {read}"
        );
        assert!(
            elapsed > Duration::from_millis(200),
            "the body was cut before its span: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_millis(500),
            "the body was cut by a clock other than the span: {elapsed:?}"
        );
        server.join().expect("the server saw the request");
    }

    /// A per-send span shortens the wait for a response head below the read/write
    /// budget the transport was built with.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_request_head_keeps_the_shorter_clock() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(1000)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_response: true,
                    timeout: Some(Duration::from_millis(200)),
                    ..Default::default()
                },
            )
            .await
            .expect_err("the request is never answered");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(600),
            "the head was waited for past the span named for it: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// A streamed request whose response turned out to be an error has its body read
    /// here, under one read/write budget of its own.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_error_body_of_a_streamed_request_keeps_a_budget() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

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
            // A failure whose stated body never arrives.
            socket
                .write_all(b"HTTP/1.1 404 Not Found\r\ncontent-length: 100\r\n\r\nabc")
                .expect("the response head");
            socket.flush().ok();
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &streamed_options())
            .await
            .expect_err("the body stops short");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(800),
            "the read of the error body kept no clock: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// An upload is judged by the span it names, whatever the read/write budget
    /// watching its chunks says.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_upload_ends_at_the_span_it_names() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        // A budget long enough that the watch over the chunks never fires first.
        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(1000)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_bytes(vec![b'x'; 16 * 1024 * 1024]));
        let started = Instant::now();

        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    timeout: Some(Duration::from_millis(300)),
                    ..Default::default()
                },
            )
            .await
            .expect_err("the body stops being taken");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(800),
            "the upload ran on past the span it named: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// The wait for a response head is one budget of its own: a request left
    /// unanswered under a longer span is cut by that budget.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_request_left_unanswered_is_cut_by_the_budget() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &streamed_options())
            .await
            .expect_err("the request is never answered");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("before a response head arrived"),
            "reported as: {text}"
        );
        assert!(
            elapsed >= Duration::from_millis(150),
            "the head was not waited for: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_millis(500),
            "the head was waited for past one budget: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// A send that streams neither way is bounded once: its head and its body share
    /// the deadline the request carries, measured from the send.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_send_that_streams_neither_way_keeps_one_deadline() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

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
            // A head that arrives inside the budget, then a body that stops moving.
            std::thread::sleep(Duration::from_millis(150));
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 100\r\n\r\nabc")
                .expect("the response head");
            socket.flush().ok();
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        // A span far longer than the budget: only the budget can end this send.
        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            timeout: Some(Duration::from_secs(60)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect_err("the body stops short");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed >= Duration::from_millis(150),
            "the head was not waited for: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_millis(300),
            "the body read started a second budget of its own: {elapsed:?}"
        );
        server.join().expect("the server saw the request");
    }

    /// A buffered request is cut by the deadline its read/write budget sets, a
    /// deadline that sits inside the far longer span of the same send.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_buffered_request_keeps_the_read_write_timeout() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect_err("the request is never answered");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_secs(1),
            "the request was cut by the budget it started under: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// A request body is judged the same way: chunks that keep arriving carry a
    /// transfer longer than the read/write budget to its end.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_upload_is_not_cut_while_its_chunks_move() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then the body it announces.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            let mut body = vec![0u8; 10 * 1024];
            socket.read_exact(&mut body).expect("the whole body");
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                .expect("the response head");
            socket.flush().ok();
            body.len()
        });

        // One chunk every 100ms, a fifth of the budget apart, for a second.
        let source = futures_util::stream::unfold(0u8, |index| async move {
            if index >= 10 {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
            Some((
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from(vec![
                    index;
                    1024
                ])),
                index + 1,
            ))
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_stream(
            crate::ByteStream::new(source),
            Some(10 * 1024),
        ));
        let started = Instant::now();

        let response = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    ..Default::default()
                },
            )
            .await
            .expect("the upload completes");
        let elapsed = started.elapsed();
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(
            server.join().expect("the server read the body"),
            10 * 1024,
            "the body arrived whole"
        );
        assert!(
            elapsed > Duration::from_millis(400),
            "the upload was ended by the read/write budget: {elapsed:?}"
        );
    }

    /// A request body whose chunks stop moving ends its send, and does it inside the
    /// span the upload runs under.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_stalled_upload_is_cut_by_the_budget() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        // One chunk, then a producer busy for far longer than the budget.
        let source = futures_util::stream::unfold(false, |done| async move {
            if done {
                tokio::time::sleep(Duration::from_secs(30)).await;
                return None;
            }
            Some((
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from_static(
                    b"first",
                )),
                true,
            ))
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_stream(
            crate::ByteStream::new(source),
            None,
        ));
        let started = Instant::now();

        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    ..Default::default()
                },
            )
            .await
            .expect_err("the body stops moving");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("no request body chunk handed over"),
            "reported as: {text}"
        );
        assert!(
            elapsed < Duration::from_secs(1),
            "the stalled upload ran on: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// A buffer upload under a watch is handed over in windows: a peer that keeps
    /// taking it carries the transfer past the read/write budget.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_in_memory_upload_is_not_cut_while_the_peer_takes_it() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        const BODY: usize = 64 * 1024 * 1024;
        const WINDOW: usize = 64 * 1024;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            // One window every 2ms: the body spans five budgets, each step of it a
            // fraction of one, and the bytes left in the kernel buffers when the last
            // window is taken drain well inside the budget that waits for the head.
            let mut taken = 0usize;
            let mut window = vec![0u8; WINDOW];
            while taken < BODY {
                socket
                    .read_exact(&mut window)
                    .expect("a window of the body");
                taken += window.len();
                std::thread::sleep(Duration::from_millis(2));
            }
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                .expect("the response head");
            socket.flush().ok();
            taken
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(400)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_bytes(vec![b'x'; BODY]));
        let started = Instant::now();

        let response = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    ..Default::default()
                },
            )
            .await
            .expect("the upload completes");
        let elapsed = started.elapsed();
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(
            server.join().expect("the server read the body"),
            BODY,
            "the body arrived whole"
        );
        assert!(
            elapsed > Duration::from_secs(1),
            "the upload ended when the peer took the body: {elapsed:?}"
        );
    }

    /// The watch over a buffer upload is a live one: a peer that takes the head and
    /// nothing else ends the send inside the span the upload runs under.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_in_memory_upload_that_stops_being_taken_is_cut_by_the_budget() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_bytes(vec![b'x'; 16 * 1024 * 1024]));
        let started = Instant::now();

        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    ..Default::default()
                },
            )
            .await
            .expect_err("the body stops being taken");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("no request body chunk handed over"),
            "reported as: {text}"
        );
        assert!(
            elapsed < Duration::from_secs(1),
            "the stalled upload ran on: {elapsed:?}"
        );
        server.join().expect("the server held the connection");
    }

    /// The wait for a head after an upload runs one budget of its own, counted from
    /// the last chunk handed over.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_head_after_an_upload_gets_one_budget() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        const CHUNKS: u8 = 5;
        const CHUNK: usize = 1024;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            let mut body = vec![0u8; usize::from(CHUNKS) * CHUNK];
            socket
                .read_exact(&mut body)
                .expect("the whole body as it arrives");
            // The body is in hand; the answer follows within one budget.
            std::thread::sleep(Duration::from_millis(100));
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                .expect("the response head");
            socket.flush().ok();
            body.iter()
                .fold(0usize, |taken, byte| taken + usize::from(*byte))
        });

        // One chunk every 100ms: the send lasts half a second past its start.
        let source = futures_util::stream::unfold(0u8, |index| async move {
            if index >= CHUNKS {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
            Some((
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from(vec![
                    index;
                    CHUNK
                ])),
                index + 1,
            ))
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_stream(
            crate::ByteStream::new(source),
            Some(usize::from(CHUNKS) as u64 * CHUNK as u64),
        ));
        let started = Instant::now();

        let response = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    ..Default::default()
                },
            )
            .await
            .expect("the head arrives inside the budget after the body");
        let elapsed = started.elapsed();
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(
            server.join().expect("the server read the body"),
            (0..CHUNKS).map(u16::from).sum::<u16>() as usize * CHUNK,
            "every chunk arrived whole"
        );
        assert!(
            elapsed > Duration::from_millis(400),
            "the send lasted longer than one budget: {elapsed:?}"
        );
    }

    /// One budget after the last chunk, the head is out of time.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_head_that_outlives_its_budget_after_an_upload_is_cut() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        const CHUNKS: u8 = 3;
        const CHUNK: usize = 1024;

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                socket
                    .read_exact(&mut byte)
                    .expect("the end of the request head");
                head.push(byte[0]);
            }
            let mut body = vec![0u8; usize::from(CHUNKS) * CHUNK];
            socket
                .read_exact(&mut body)
                .expect("the whole body as it arrives");
            // The body is in hand; the answer never comes within one budget.
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let source = futures_util::stream::unfold(0u8, |index| async move {
            if index >= CHUNKS {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(60)).await;
            Some((
                Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from(vec![
                    index;
                    CHUNK
                ])),
                index + 1,
            ))
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_stream(
            crate::ByteStream::new(source),
            Some(usize::from(CHUNKS) as u64 * CHUNK as u64),
        ));
        let started = Instant::now();

        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    ..Default::default()
                },
            )
            .await
            .expect_err("the head is late past one budget");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("before a response head arrived"),
            "reported as: {text}"
        );
        assert!(
            elapsed >= Duration::from_millis(350),
            "the head was waited for from the last chunk: {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(1),
            "the wait after the body was one budget: {elapsed:?}"
        );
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

    /// A redirect reaches the caller as a 3xx response by default.
    #[tokio::test]
    async fn send_does_not_follow_a_redirect_by_default() {
        let mut server = mockito::Server::new_async().await;
        let location = format!("{}/moved", server.url());
        let moved = server.mock("GET", "/moved").expect(0).create_async().await;
        let original = server
            .mock("GET", "/key")
            .with_status(302)
            .with_header("location", &location)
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
        assert_eq!(response.status, StatusCode::FOUND);
        original.assert();
        moved.assert();
    }

    /// `enabled_redirect(false)` reaches the caller as a 3xx response too.
    #[tokio::test]
    async fn send_does_not_follow_a_redirect_when_disabled() {
        let mut server = mockito::Server::new_async().await;
        let location = format!("{}/moved", server.url());
        let moved = server.mock("GET", "/moved").expect(0).create_async().await;
        let original = server
            .mock("GET", "/key")
            .with_status(302)
            .with_header("location", &location)
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            enabled_redirect: Some(false),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::FOUND);
        original.assert();
        moved.assert();
    }

    /// `enabled_redirect(true)` follows the hop and returns the final response.
    #[tokio::test]
    async fn send_follows_a_redirect_when_enabled() {
        let mut server = mockito::Server::new_async().await;
        let location = format!("{}/moved", server.url());
        let original = server
            .mock("GET", "/key")
            .with_status(302)
            .with_header("location", &location)
            .expect(1)
            .create_async()
            .await;
        let moved = server
            .mock("GET", "/moved")
            .with_status(200)
            .with_body("arrived")
            .expect(1)
            .create_async()
            .await;

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            enabled_redirect: Some(true),
            ..Default::default()
        })
        .expect("transport from the config");
        let mut request = RequestMessage::new(http::Method::GET, format!("{}/key", server.url()));

        let response = transport
            .send(&mut request, &RequestOptions::default())
            .await
            .expect("the request is sent");
        assert_eq!(response.status, StatusCode::OK);
        match response.body {
            ResponseBody::Buffered(bytes) => {
                assert_eq!(bytes, bytes::Bytes::from_static(b"arrived"))
            }
            ResponseBody::Stream(_) => panic!("the body was streamed"),
        }
        original.assert();
        moved.assert();
    }

    /// A budget at the top of the range leaves the clocks out: an upload paced past
    /// one budget runs to its end on the span alone, where the same body is cut.
    #[tokio::test(flavor = "multi_thread")]
    async fn an_upload_paced_past_its_budget_runs_on_the_span_alone() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let mut whole = 0usize;
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().expect("accepted connection");
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match socket.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => break,
                    }
                }
                // The peer keeps taking the body; an aborted attempt ends the read.
                let mut left = 4 * 1024;
                let mut buf = vec![0u8; 1024];
                while left > 0 {
                    match socket.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(read) => left -= read,
                    }
                }
                whole = 4 * 1024 - left;
                socket
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                    .ok();
                socket.flush().ok();
            }
            whole
        });

        // One chunk every 300ms: past one budget, well inside the span.
        let paced = || {
            let source = futures_util::stream::unfold(0u8, |index| async move {
                if index >= 4 {
                    return None;
                }
                tokio::time::sleep(Duration::from_millis(300)).await;
                Some((
                    Ok::<_, Box<dyn std::error::Error + Send + Sync>>(bytes::Bytes::from(vec![
                        index;
                        1024
                    ])),
                    index + 1,
                ))
            });
            RequestBody::from_stream(crate::ByteStream::new(source), Some(4 * 1024))
        };

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");

        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(paced());
        let started = Instant::now();
        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    timeout: Some(Duration::from_secs(5)),
                    ..Default::default()
                },
            )
            .await
            .expect_err("the chunks stop moving");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("with no request body chunk handed over"),
            "reported as: {text}"
        );
        assert!(
            elapsed < Duration::from_millis(900),
            "the upload ran on past its budget: {elapsed:?}"
        );

        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(paced());
        let started = Instant::now();
        let response = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_request: true,
                    read_write_timeout: Some(Duration::MAX),
                    timeout: Some(Duration::from_secs(5)),
                    ..Default::default()
                },
            )
            .await
            .expect("the span covers the whole upload");
        let elapsed = started.elapsed();
        assert_eq!(response.status, StatusCode::OK);
        assert!(
            elapsed > Duration::from_millis(900),
            "the upload finished without the gaps it was paced with: {elapsed:?}"
        );
        assert_eq!(
            server.join().expect("the peer read both bodies"),
            4 * 1024,
            "the second body did not arrive whole"
        );
    }

    /// A buffered body is uploaded the same way: with the span alone it arrives whole
    /// past a late head, where a budget of any ordinary size cuts the send.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_buffered_upload_past_its_budget_runs_on_the_span_alone() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let mut whole = 0usize;
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().expect("accepted connection");
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match socket.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => break,
                    }
                }
                // The body is taken, and the head it waits for is late past one budget.
                let mut read = 0usize;
                let mut buf = vec![0u8; 1024];
                while read < 8 * 1024 {
                    match socket.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => read += n,
                    }
                }
                whole = read;
                std::thread::sleep(Duration::from_millis(400));
                socket
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                    .ok();
                socket.flush().ok();
            }
            whole
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let uploading = |budget: Option<Duration>| RequestOptions {
            stream_request: true,
            read_write_timeout: budget,
            timeout: Some(Duration::from_secs(5)),
            ..Default::default()
        };

        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_bytes(vec![b'x'; 8 * 1024]));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &uploading(None))
            .await
            .expect_err("the head is late past one budget");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(900),
            "the upload ran on past its budget: {elapsed:?}"
        );

        let mut request = RequestMessage::new(http::Method::PUT, format!("http://{addr}/key"));
        request.body = Some(RequestBody::from_bytes(vec![b'x'; 8 * 1024]));
        let response = transport
            .send(&mut request, &uploading(Some(Duration::MAX)))
            .await
            .expect("the span covers the whole upload");
        assert_eq!(response.status, StatusCode::OK);
        assert_eq!(
            server.join().expect("the peer read both bodies"),
            8 * 1024,
            "the body did not arrive whole"
        );
    }

    /// A head that stops arriving is waited for on the span alone once the budget names
    /// no clock of its own, while a budget of any ordinary size still cuts the wait.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_late_head_is_waited_for_on_the_span_alone() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            for _ in 0..4 {
                let (mut socket, _) = listener.accept().expect("accepted connection");
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match socket.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => break,
                    }
                }
                // The head is late past one budget and well inside the span.
                std::thread::sleep(Duration::from_millis(400));
                socket
                    .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                    .ok();
                socket.flush().ok();
            }
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let streamed = |budget: Option<Duration>| RequestOptions {
            stream_response: true,
            read_write_timeout: budget,
            timeout: Some(Duration::from_secs(5)),
            ..Default::default()
        };

        // A budget of an ordinary size is a clock of its own.
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &streamed(Some(Duration::from_millis(200))))
            .await
            .expect_err("the head is late past one budget");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("before a response head arrived"),
            "reported as: {text}"
        );
        assert!(
            elapsed < Duration::from_millis(900),
            "the head was waited for past its budget: {elapsed:?}"
        );

        // The span alone waits for the same head.
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let response = transport
            .send(&mut request, &streamed(Some(Duration::MAX)))
            .await
            .expect("the head arrives inside the span");
        let elapsed = started.elapsed();
        assert_eq!(response.status, StatusCode::OK);
        assert!(
            elapsed > Duration::from_millis(300),
            "the head arrived before the peer sent it: {elapsed:?}"
        );

        // A budget of zero is a budget, and a clock runs on it.
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(&mut request, &streamed(Some(Duration::ZERO)))
            .await
            .expect_err("a zero budget does not wait");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(350),
            "a zero budget waited for the head: {elapsed:?}"
        );

        // An unset budget is inherited, not left out.
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let err = transport
            .send(&mut request, &streamed(None))
            .await
            .expect_err("the budget the transport was built with still applies");
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("200ms"),
            "the inherited budget is missing from: {text}"
        );
        server.join().expect("the peer answered every head");
    }

    /// A body read inside the send keeps to the span alone once the budget names no clock
    /// of its own:
    /// a small success body and an error body both arrive past one budget.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_body_read_inside_the_send_runs_on_the_span_alone() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let answers = [
                ("HTTP/1.1 200 OK\r\ncontent-length: 4096\r\n", 4096),
                ("HTTP/1.1 200 OK\r\ncontent-length: 4096\r\n", 4096),
                ("HTTP/1.1 404 Not Found\r\ncontent-length: 1024\r\n", 1024),
            ];
            for (head, size) in answers {
                let (mut socket, _) = listener.accept().expect("accepted connection");
                let mut request_head = Vec::new();
                let mut byte = [0u8; 1];
                while !request_head.ends_with(b"\r\n\r\n") {
                    match socket.read(&mut byte) {
                        Ok(1) => request_head.push(byte[0]),
                        _ => break,
                    }
                }
                // The head goes out at once, the body 400ms later.
                socket.write_all(head.as_bytes()).ok();
                socket.write_all(b"connection: close\r\n\r\n").ok();
                socket.flush().ok();
                std::thread::sleep(Duration::from_millis(400));
                socket.write_all(&vec![b'b'; size]).ok();
                socket.flush().ok();
            }
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let streamed = |budget: Option<Duration>| RequestOptions {
            stream_response: true,
            read_write_timeout: budget,
            timeout: Some(Duration::from_secs(5)),
            ..Default::default()
        };

        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let err = transport
            .send(&mut request, &streamed(Some(Duration::from_millis(200))))
            .await
            .expect_err("the body is late past one budget");
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("with no response body chunk arriving"),
            "reported as: {text}"
        );

        // A body read here under the span alone is not timed by a clock of its own.
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let response = transport
            .send(&mut request, &streamed(Some(Duration::MAX)))
            .await
            .expect("the body arrives inside the span");
        let elapsed = started.elapsed();
        assert_eq!(response.status, StatusCode::OK);
        match response.body {
            ResponseBody::Buffered(bytes) => assert_eq!(bytes.len(), 4096),
            ResponseBody::Stream(_) => panic!("the body was streamed"),
        }
        assert!(
            elapsed > Duration::from_millis(300),
            "the body was read before the peer sent it: {elapsed:?}"
        );

        // An error body of a streamed send takes the same reading.
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let response = transport
            .send(&mut request, &streamed(Some(Duration::MAX)))
            .await
            .expect("the error body arrives inside the span");
        assert_eq!(response.status, StatusCode::NOT_FOUND);
        match response.body {
            ResponseBody::Buffered(bytes) => assert_eq!(bytes.len(), 1024),
            ResponseBody::Stream(_) => panic!("the body was streamed"),
        }
        server.join().expect("the peer served every request");
    }

    /// A body handed out as a stream is read past one budget when the span alone bounds
    /// the send.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_streamed_body_paced_past_its_budget_runs_on_the_span_alone() {
        use futures_util::StreamExt;
        use std::io::{Read, Write};
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut socket, _) = listener.accept().expect("accepted connection");
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match socket.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => break,
                    }
                }
                socket
                    .write_all(
                        b"HTTP/1.1 200 OK\r\ncontent-length: 262144\r\nconnection: close\r\n\r\n",
                    )
                    .ok();
                // Four chunks of a body above the small-body threshold, 300ms apart.
                let chunk = vec![b'a'; 64 * 1024];
                for _ in 0..4 {
                    std::thread::sleep(Duration::from_millis(300));
                    socket.write_all(&chunk).ok();
                    socket.flush().ok();
                }
            }
        });

        let transport = ReqwestHttpTransport::from_config(&TransportConfig {
            read_write_timeout: Some(Duration::from_millis(200)),
            ..Default::default()
        })
        .expect("transport from the config");
        let streamed = |budget: Option<Duration>| RequestOptions {
            stream_response: true,
            read_write_timeout: budget,
            timeout: Some(Duration::from_secs(10)),
            ..Default::default()
        };

        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let response = transport
            .send(&mut request, &streamed(Some(Duration::from_millis(200))))
            .await
            .expect("the head arrives");
        let ResponseBody::Stream(mut body) = response.body else {
            panic!("the body was not streamed");
        };
        let err = body
            .next()
            .await
            .expect("a read is attempted")
            .expect_err("the first chunk is late past one budget");
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            text.contains("with no response body chunk arriving"),
            "reported as: {text}"
        );
        drop(body);

        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let response = transport
            .send(&mut request, &streamed(Some(Duration::MAX)))
            .await
            .expect("the head arrives");
        let ResponseBody::Stream(mut body) = response.body else {
            panic!("the body was not streamed");
        };
        let started = Instant::now();
        let mut read = 0usize;
        while let Some(item) = body.next().await {
            read += item.expect("the chunks outlive one budget").len();
        }
        let elapsed = started.elapsed();
        assert_eq!(read, 4 * 64 * 1024, "the body stopped short");
        assert!(
            elapsed > Duration::from_millis(900),
            "the gaps between chunks went unwaited: {elapsed:?}"
        );
        server.join().expect("the peer sent both bodies");
    }

    /// The span alone still ends a send the peer never answers: a budget at the top of the
    /// range is left out, not turned into a wait.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_span_only_send_still_ends_at_its_span() {
        use std::io::Read;
        use std::net::TcpListener;
        use std::time::{Duration, Instant};

        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener");
        let addr = listener.local_addr().expect("listener address");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().expect("accepted connection");
            // Read the request head, then stay silent.
            let mut head = Vec::new();
            let mut byte = [0u8; 1];
            while !head.ends_with(b"\r\n\r\n") {
                match socket.read(&mut byte) {
                    Ok(1) => head.push(byte[0]),
                    _ => break,
                }
            }
            std::thread::sleep(Duration::from_millis(1500));
            drop(socket);
        });

        let transport = ReqwestHttpTransport::from_config(&Default::default())
            .expect("transport from the default config");
        let mut request = RequestMessage::new(http::Method::GET, format!("http://{addr}/key"));
        let started = Instant::now();
        let err = transport
            .send(
                &mut request,
                &RequestOptions {
                    stream_response: true,
                    read_write_timeout: Some(Duration::MAX),
                    timeout: Some(Duration::from_millis(300)),
                    ..Default::default()
                },
            )
            .await
            .expect_err("the peer never answers");
        let elapsed = started.elapsed();
        let (code, text) = transport_error(err);
        assert_eq!(code, TransportErrorCode::Timeout, "reported as: {text}");
        assert!(
            elapsed < Duration::from_millis(900),
            "the send ran on past the span it named: {elapsed:?}"
        );
        server.join().expect("the peer held the connection");
    }
}
