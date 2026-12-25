use std::any::TypeId;
use std::error::Error;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use chrono::{DateTime, Utc};
use url::{Host, Url};

use crate::client::{ClientOptions, ClientOptionsFn, PresignResult};
use crate::config::Config;
use crate::credential::AnonymousCredentialsProvider;
use crate::log::{Logger, StandardLogPrinter, StandardLogger};
use crate::retry::{Retryer, Standard as StandardRetryer};
use crate::signer::{Signer, SignerV1, SignerV4};
use crate::transport::{
    HttpTransport, RequestMessage, RequestOptions, ReqwestHttpTransport, ResponseMessage,
    TransportConfig,
};
use crate::utils::{
    EndpointKind, add_endpoint_scheme, default_user_agent, endpoint_from_region,
    is_valid_account_id, is_valid_endpoint, is_valid_region, lookup_mime_type, url_encode,
    url_encode_path,
};
use crate::{
    ClientError, Crc64Observer, FeatureFlags, Headers, OPM_STREAM_REQUEST, OPM_STREAM_RESPONSE,
    OperationInput, OperationMetadata, OperationOptions, OperationOutput, ProgressCallback,
    ProgressObserver, ResponseHandler, SignatureVersion, StreamObserver, TeeContent, UrlStyle,
    add_response_handler, crc64_response_checker,
};

use super::{
    ExecuteContext, ExecuteStack, MeasuredClockOffset, ResponseCheckerExecuteMiddleware,
    RetryerExecuteMiddleware, SignerExecuteMiddleware, TransportExecuteMiddleware,
    service_error_handler,
};

/// The stored clock offset is replaced when a measured one differs from it by
/// more than this many seconds.
const CLOCK_SKEW_UPDATE_THRESHOLD: i64 = 60;

/// The runtime state derived from the client options once, at the end of
/// construction.
#[derive(Default)]
pub(crate) struct ClientInnerOptions {
    /// The signing clock offset in seconds, best effort across operations.
    clock_offset: AtomicI64,
    /// The client logger, built from the configured log level and log printer.
    #[allow(dead_code)]
    pub(crate) logger: Option<Arc<dyn Logger>>,
    pub(crate) user_agent: String,
    /// The parsed [`ClientOptions::endpoint`], the base every request URL is
    /// built from.
    pub(crate) endpoint_url: Option<Url>,
    /// A configuration error found while constructing the client but deferred to
    /// the first operation, which then fails without sending a request.
    pub(crate) init_error: Option<ClientError>,
}

impl ClientInnerOptions {
    /// The signing clock offset in seconds.
    pub(crate) fn clock_offset(&self) -> i64 {
        self.clock_offset.load(Ordering::Relaxed)
    }

    /// Stores the signing clock offset in seconds.
    pub(crate) fn set_clock_offset(&self, offset: i64) {
        self.clock_offset.store(offset, Ordering::Relaxed);
    }
}

/// The shared implementation core behind the public `Client` facade.
///
/// Bundles the resolved options, the internal runtime options and the executor
/// stack, and owns the engine behaviour (`invoke_operation` / `presign`). The
/// facade owns one shared pointer and forwards its call entry points here,
/// while the engine state and logic live in this type.
///
/// Fields are `pub(crate)` so the facade (`Client::new`) in `crate::client`
/// can construct it across the module boundary. The whole type is
/// crate-private and never leaks into the public API.
pub(crate) struct ClientImpl {
    pub(crate) options: ClientOptions,
    pub(crate) inner_options: ClientInnerOptions,
    pub(crate) execute_stack: ExecuteStack,
}

impl ClientImpl {
    pub(crate) fn new(
        config: &Config,
        fns: &[ClientOptionsFn],
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let http_transport = resolve_http_transport(config)?;
        Ok(Self::assemble(config, fns, http_transport))
    }

    pub(crate) fn from_config(config: &Config, fns: &[ClientOptionsFn]) -> Self {
        let http_transport = resolve_http_transport(config)
            .unwrap_or_else(|error| Arc::new(FailedTransport(Arc::from(error))));
        Self::assemble(config, fns, http_transport)
    }

    fn assemble(
        config: &Config,
        fns: &[ClientOptionsFn],
        http_transport: Arc<dyn HttpTransport>,
    ) -> Self {
        let endpoint = resolve_endpoint(config);
        let retryer = resolve_retryer(config);
        let signer = resolve_signer(config);
        let url_style = resolve_url_style(config, endpoint.as_deref());
        let feature_flags = resolve_feature_flags(config);

        let mut options = ClientOptions {
            product: "oss".to_string(),
            region: config.region.clone().unwrap_or_default(),
            endpoint,
            retryer,
            signer,
            credentials_provider: config.credentials_provider.clone(),
            http_transport,
            url_style,
            feature_flags,
            additional_headers: config.additional_headers.clone(),
            bucket_name_resolver: None,
            endpoint_provider: None,
        };

        // Apply the client-option functional modifiers in order, after the
        // configuration is resolved; they override any resolved option.
        for f in fns {
            f(&mut options);
        }

        // Build the internal runtime options after the client options are
        // finalized (resolved + fns applied).
        let inner_options = ClientInnerOptions {
            clock_offset: AtomicI64::new(0),
            endpoint_url: parse_endpoint(options.endpoint.as_deref()),
            init_error: resolve_init_error(config),
            // An unset log level resolves to LogLevel::Off, so a client built from
            // a plain Config is silent.
            logger: Some(Arc::new(StandardLogger::new(
                config
                    .log_printer
                    .clone()
                    .unwrap_or(Arc::new(StandardLogPrinter::default())),
                config.log_level.unwrap_or_default(),
            ))),
            user_agent: resolve_user_agent(config),
        };

        // Assemble the executor stack: Retryer -> Signer -> ResponseChecker -> Transport.
        // The first pushed middleware is the outermost; retries re-sign and
        // re-check the response on every attempt.
        let transport = Arc::new(TransportExecuteMiddleware::new(
            options.http_transport.clone(),
        ));
        let mut stack = ExecuteStack::new(transport);

        let retryer = options.retryer.clone();
        stack.push(
            Arc::new(move |next| Arc::new(RetryerExecuteMiddleware::new(next, retryer.clone()))),
            "Retryer",
        );

        let signer = options.signer.clone();
        let credentials_provider = options.credentials_provider.clone();
        stack.push(
            Arc::new(move |next| {
                Arc::new(SignerExecuteMiddleware::new(
                    next,
                    signer.clone(),
                    credentials_provider.clone(),
                ))
            }),
            "Signer",
        );

        stack.push(
            Arc::new(|next| Arc::new(ResponseCheckerExecuteMiddleware::new(next))),
            "ResponseChecker",
        );

        // Finalize the chain once here; execute uses the prebuilt handler with
        // no locking.
        stack.apply();

        Self {
            options,
            inner_options,
            execute_stack: stack,
        }
    }

    /// Invokes an operation on the Alibaba Cloud OSS service.
    ///
    /// Verifies the input and options, merges the per-operation options into a
    /// fresh execute context, builds the request message from the input, then
    /// runs them through the executor stack (Retryer -> Signer ->
    /// ResponseChecker -> Transport).
    ///
    /// The input is taken by value: its method, headers and body move into the
    /// request message. Callers that borrow an input from elsewhere clone it at
    /// their own boundary.
    pub(crate) async fn invoke_operation(
        &self,
        input: OperationInput,
        opts: OperationOptions,
    ) -> Result<OperationOutput, Box<dyn std::error::Error + Send + Sync>> {
        self.verify_operation(&input)?;

        let mut context = ExecuteContext::default();
        self.apply_operation_options(&mut context, &input, &opts);
        let mut request = self.apply_operation_input(&mut context, input)?;

        let response = self.execute_stack.execute(&mut request, &mut context).await;
        self.sync_clock_offset(&context);
        let response = response?;

        Ok(OperationOutput {
            status: i32::from(response.status.as_u16()),
            headers: Headers::from_header_map(&response.headers),
            body: response.body,
            op_metadata: OperationMetadata::default(),
        })
    }

    /// Presigns the operation input, returning a URL with the signature in
    /// query parameters. The request is signed directly without going through
    /// the executor stack (no retry, no transport).
    ///
    /// `expiration` is the moment the URL stops being valid and defaults to 15
    /// minutes from now.
    ///
    /// The input is taken by value: its method, headers and body move into the
    /// request message. Callers that borrow an input from elsewhere clone it at
    /// their own boundary.
    pub(crate) async fn presign(
        &self,
        input: OperationInput,
        expiration: Option<DateTime<Utc>>,
    ) -> Result<PresignResult, Box<dyn std::error::Error + Send + Sync>> {
        self.verify_operation(&input)?;

        // A missing credentials provider is rejected.
        let provider = match &self.options.credentials_provider {
            Some(provider) => provider,
            None => {
                return Err(Box::new(ClientError::new(
                    "IllegalArgument",
                    "Credentials provider is null.",
                )));
            }
        };

        let now = Utc::now();
        let expiration = expiration.unwrap_or(now + Duration::from_secs(15 * 60));

        let mut context = ExecuteContext::default();
        self.apply_operation_options(&mut context, &input, &OperationOptions::default());
        context.signing_context.clock_offset = 0;
        let mut request = self.apply_operation_input(&mut context, input)?;

        // V4 presigned URLs are valid for at most 7 days.
        if self.is_v4_signer() {
            let duration = (expiration - now).to_std().map_err(|_| {
                ClientError::new("InvalidParameter", "expiration is before the current time")
            })?;
            if duration > Duration::from_secs(7 * 24 * 3600) {
                return Err(Box::new(ClientError::new(
                    "InvalidParameter",
                    "expiration exceeds the maximum of 7 days for V4 signature",
                )));
            }
        }

        // A presigned URL carries the signature in its query parameters.
        context.signing_context.auth_method_query = true;
        context.signing_context.sign_time = Some(now);
        context.signing_context.time = Some(expiration);

        // Anonymous credentials yield an unsigned URL.
        let signed = provider.as_ref().type_id() != TypeId::of::<AnonymousCredentialsProvider>();
        if signed {
            let credentials = provider.get_credentials().await.map_err(|err| {
                ClientError::with_source(
                    "CredentialsFetchException",
                    "fetch credentials failed",
                    err,
                )
            })?;
            if !credentials.has_keys() {
                return Err(Box::new(ClientError::new(
                    "CredentialsException",
                    "credentials is empty",
                )));
            }
            context.signing_context.credentials = Some(credentials);
            self.options
                .signer
                .sign(&mut context.signing_context, &mut request)?;
        }

        // Signed headers: only the headers covered by the signature travel back
        // to the caller (content-type, content-md5, x-oss-* and, for V4, the
        // configured additional headers).
        let additional_keys: Vec<String> = if self.is_v4_signer() {
            self.options
                .additional_headers
                .iter()
                .map(|s| s.to_lowercase())
                .collect()
        } else {
            Vec::new()
        };
        let mut signed_headers = Headers::new();
        if signed {
            for (name, value) in request.headers.iter() {
                let low = name.as_str();
                if low == "content-type"
                    || low == "content-md5"
                    || low.starts_with("x-oss-")
                    || additional_keys.iter().any(|key| key == low)
                {
                    if let Ok(value) = value.to_str() {
                        signed_headers.insert(low, value);
                    }
                }
            }
        }

        Ok(PresignResult {
            url: request.uri,
            method: request.method,
            expiration: signed.then_some(expiration),
            signed_headers,
        })
    }

    /// Validates the operation input and the resolved client options: the
    /// deferred configuration error, input fields and the endpoint / V4-region
    /// requirements.
    fn verify_operation(
        &self,
        input: &OperationInput,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // A configuration error found at construction fails the operation before
        // anything else and never reaches the transport.
        if let Some(error) = &self.inner_options.init_error {
            return Err(Box::new(ClientError::new(error.code(), error.message())));
        }

        // Input fields: method, bucket name, object name.
        input.validate()?;

        if let Some(bucket) = &input.bucket {
            if bucket.is_empty() {
                return Err(Box::new(ClientError::new(
                    "InvalidParameter",
                    "bucket parameter cannot be empty",
                )));
            }
        }

        if let Some(key) = &input.key {
            if key.is_empty() {
                return Err(Box::new(ClientError::new(
                    "InvalidParameter",
                    "key parameter cannot be empty",
                )));
            }
        }

        // The endpoint is required, and one set by a client-option modifier has
        // to be a parsable URL.
        match (
            self.options.endpoint.as_deref(),
            self.inner_options.endpoint_url.as_ref(),
        ) {
            (None, _) => {
                return Err(Box::new(ClientError::new(
                    "InvalidConfiguration",
                    "endpoint is not set",
                )));
            }
            (Some(endpoint), None) => {
                return Err(Box::new(ClientError::new(
                    "InvalidConfiguration",
                    &format!("endpoint {} is invalid", endpoint),
                )));
            }
            (Some(_), Some(_)) => {}
        }

        // Region is required for the V4 signature.
        if self.is_v4_signer() && self.options.region.is_empty() {
            return Err(Box::new(ClientError::new(
                "InvalidConfiguration",
                "region is not set (required for V4 signature)",
            )));
        }

        Ok(())
    }

    /// Merges the per-operation options and the client defaults into the
    /// execute context: retry limit, per-attempt timeout, feature flags,
    /// response handlers, the streamed-body flags, the signing context and the clock
    /// offset slot.
    fn apply_operation_options(
        &self,
        context: &mut ExecuteContext,
        input: &OperationInput,
        opts: &OperationOptions,
    ) {
        context.retry_max_attempts = opts
            .retry_max_attempts
            .unwrap_or_else(|| self.options.retryer.max_attempts());
        // One clock for the attempt: a budget at the top of the range stands for
        // "no stall clock", and a transport cuts the attempt by its span alone.
        context.read_write_timeout = if opts.timeout_only {
            Some(Duration::MAX)
        } else {
            opts.read_write_timeout
        };
        context.timeout = opts.timeout;

        // The slot is absent when a clock skew is not corrected.
        let clock_offset = self
            .corrects_clock_skew()
            .then(|| Arc::new(MeasuredClockOffset::new()));
        context.clock_offset = clock_offset.clone();

        // Response handlers: the service-error handler runs first, then the
        // per-operation operation-metadata handlers.
        context
            .on_response_message
            .push(service_error_handler(clock_offset));
        context.stream_response = input.op_metadata.has(OPM_STREAM_RESPONSE);
        context.stream_request = input.op_metadata.has(OPM_STREAM_REQUEST);
        if let Some(handlers_rc) = input.op_metadata.get("opm-response-handler") {
            if let Some(handlers_vec) = handlers_rc.downcast_ref::<Vec<ResponseHandler>>() {
                for handler in handlers_vec {
                    context.on_response_message.push(handler.clone());
                }
            }
        }

        // Base signing inputs. Only the presign path switches the auth method
        // to query, and it does so on the signing context.
        let signing = &mut context.signing_context;
        signing.product = Some(self.options.product.clone());
        signing.region = Some(self.options.region.clone());
        signing.clock_offset = self.inner_options.clock_offset();
        signing.additional_headers = self.options.additional_headers.clone();
    }

    /// Whether a clock skew is corrected.
    fn corrects_clock_skew(&self) -> bool {
        self.options
            .feature_flags
            .contains(FeatureFlags::CORRECT_CLOCK_SKEW)
    }

    /// Sets the Content-Type of `input` from its object name, when the feature is
    /// enabled and no Content-Type is set. An unrecognizable name yields
    /// `application/octet-stream`.
    pub(crate) fn detect_mime_type(&self, input: &mut OperationInput) {
        if !self
            .options
            .feature_flags
            .contains(FeatureFlags::AUTO_DETECT_MIME_TYPE)
        {
            return;
        }
        if input.headers.contains_key("Content-Type") {
            return;
        }
        let Some(key) = input.key.as_deref() else {
            return;
        };
        input.headers.insert("Content-Type", lookup_mime_type(key));
    }

    /// Whether an uploaded body is checked against the CRC64 the server states.
    pub(crate) fn checks_crc64_upload(&self) -> bool {
        self.options
            .feature_flags
            .contains(FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD)
    }

    /// Observes the body of `input` as the transport takes it: the CRC64 of what
    /// was sent is compared against the response, and `progress` sees the same
    /// chunks. Does nothing when the body is absent, the feature is off and no
    /// callback was given.
    pub(crate) fn observe_upload(
        &self,
        input: &mut OperationInput,
        progress: Option<ProgressCallback>,
    ) {
        let crc = self
            .checks_crc64_upload()
            .then(|| Arc::new(Crc64Observer::new(0)));
        let observer = self.tee_body(input, progress, crc);
        if let Some(observer) = observer {
            add_response_handler(input, crc64_response_checker(observer));
        }
    }

    /// Observes the body of an append the way [`crate::Client::append_object`]
    /// needs it: the CRC64 starts from `init_crc`, the value the object had
    /// before this append, because the service states the CRC64 of the whole
    /// object, and the check is left out of the retry loop so a mismatch never
    /// appends twice. The caller compares the returned observer against the
    /// result. Nothing is mounted without a starting value, and progress still
    /// works when the feature is off.
    pub(crate) fn observe_append_upload(
        &self,
        input: &mut OperationInput,
        progress: Option<ProgressCallback>,
        init_crc: Option<u64>,
    ) -> Option<Arc<Crc64Observer>> {
        let crc = match (self.checks_crc64_upload(), init_crc) {
            (true, Some(init)) => Some(Arc::new(Crc64Observer::new(init))),
            _ => None,
        };
        self.tee_body(input, progress, crc)
    }

    /// Wraps `input`'s body in the observers that see its bytes, returning the
    /// CRC64 observer when one was mounted. There is nothing to observe when a
    /// body is absent or neither observer was asked for.
    fn tee_body(
        &self,
        input: &mut OperationInput,
        progress: Option<ProgressCallback>,
        crc: Option<Arc<Crc64Observer>>,
    ) -> Option<Arc<Crc64Observer>> {
        if crc.is_none() && progress.is_none() {
            return None;
        }
        let body = input.body.take()?;

        let mut observers: Vec<Arc<dyn StreamObserver>> = Vec::new();
        if let Some(observer) = &crc {
            observers.push(observer.clone());
        }
        if let Some(callback) = progress {
            observers.push(Arc::new(ProgressObserver::new(
                callback,
                body.content_length(),
            )));
        }
        input.body = Some(Arc::new(TeeContent::new(body, observers)));
        crc
    }

    /// Stores the clock offset measured during the operation, when one was and
    /// it differs from the stored one by more than the update threshold.
    fn sync_clock_offset(&self, context: &ExecuteContext) {
        let Some(measured) = context.clock_offset.as_ref().and_then(|slot| slot.get()) else {
            return;
        };
        let stored = self.inner_options.clock_offset();
        if (measured - stored).abs() > CLOCK_SKEW_UPDATE_THRESHOLD {
            self.inner_options.set_clock_offset(measured);
        }
    }

    /// Builds the request message from the operation input and fills the
    /// input-derived signing fields: signing bucket/key, URL, headers, signing
    /// time and body. Takes the input by value and moves its method, headers
    /// and body into the request.
    fn apply_operation_input(
        &self,
        context: &mut ExecuteContext,
        input: OperationInput,
    ) -> Result<RequestMessage, Box<dyn std::error::Error + Send + Sync>> {
        // Resolve the bucket name for signing only; input.bucket stays the
        // logical name used for addressing. An empty resolved name means the
        // signature covers no bucket.
        context.signing_context.bucket = input
            .bucket
            .as_ref()
            .map(|bucket| match &self.options.bucket_name_resolver {
                Some(resolver) => resolver(&input),
                None => bucket.clone(),
            })
            .filter(|name| !name.is_empty());
        context.signing_context.key = input.key.clone();

        // URL: the endpoint provider fully replaces the default host/path
        // construction; the query string is appended in both cases and is
        // covered by the signature.
        let mut url = if let Some(provider) = &self.options.endpoint_provider {
            provider(&input).map_err(|e| {
                ClientError::new(
                    "IllegalArgument",
                    &format!("EndpointProvider returns error, detail is {}", e),
                )
            })?
        } else {
            let endpoint =
                self.inner_options.endpoint_url.as_ref().ok_or_else(|| {
                    ClientError::new("InvalidConfiguration", "endpoint is not set")
                })?;
            let (host, path) = self.build_url(endpoint, &input);
            format!("{}://{}{}", endpoint.scheme(), host, path)
        };
        if !input.parameters.is_empty() {
            // Sorted keys keep the URL (and thus the signature) deterministic.
            // Keys and values are percent-escaped.
            let mut keys: Vec<&String> = input.parameters.keys().collect();
            keys.sort();
            url = format!(
                "{}?{}",
                url,
                keys.iter()
                    .map(|k| {
                        let v = &input.parameters[*k];
                        if !v.is_empty() {
                            format!("{}={}", url_encode(k), url_encode(v))
                        } else {
                            url_encode(k)
                        }
                    })
                    .collect::<Vec<String>>()
                    .join("&")
            );
        }
        let mut request = RequestMessage::new(input.method, url);
        for (k, v) in input.headers {
            request.insert_header(&k, v)?;
        }
        request.insert_header("User-Agent", self.inner_options.user_agent.clone())?;

        // Signing time: from the x-oss-date header or the "SignTime" metadata.
        context.signing_context.time = if let Some(date_str) = request.header("x-oss-date") {
            let datetime: DateTime<Utc> = DateTime::parse_from_rfc2822(date_str)
                .map(|dt| dt.into())
                .or_else(|_| date_str.parse::<DateTime<Utc>>())
                .map_err(|_| {
                    ClientError::new(
                        "InvalidParameter",
                        &format!("invalid {} header: {}", "x-oss-date", date_str),
                    )
                })?;
            Some(datetime)
        } else if let Some(sign_time) = input.op_metadata.get("SignTime") {
            Some(*sign_time.downcast_ref::<DateTime<Utc>>().ok_or_else(|| {
                ClientError::new(
                    "InvalidParameter",
                    "Invalid sign time in operation metadata",
                )
            })?)
        } else {
            None
        };

        context.signing_context.sub_resource = input
            .op_metadata
            .get("SubResource")
            .and_then(|value| value.downcast_ref::<Vec<String>>())
            .cloned()
            .unwrap_or_default();

        // Body: the shared content handle moves into the request.
        request.body = input.body;

        Ok(request)
    }

    /// Builds the host and the path of the request URL from the parsed endpoint
    /// and the addressing style: virtual-hosted style puts the bucket in the
    /// host, path style puts it first in the path, and cname style uses the
    /// endpoint as it is. The key is escaped as a path.
    fn build_url(&self, endpoint: &Url, input: &OperationInput) -> (String, String) {
        // The authority keeps the endpoint port.
        let Some(endpoint_host) = endpoint.host_str() else {
            return (String::new(), String::new());
        };
        let endpoint_string = match endpoint.port() {
            Some(port) => format!("{}:{}", endpoint_host, port),
            None => endpoint_host.to_string(),
        };

        let mut paths = vec![];

        let host = if let Some(bucket) = input.bucket.as_ref() {
            match self.options.url_style {
                UrlStyle::Path => {
                    paths.push(bucket.clone());
                    // Bucket-only URLs keep a trailing slash.
                    if input.key.is_none() {
                        paths.push(String::new());
                    }
                    endpoint_string
                }
                UrlStyle::CName => endpoint_string,
                // VirtualHosted and VirtualHostedAlias both address the bucket in the host.
                _ => format!("{}.{}", bucket, endpoint_string),
            }
        } else {
            endpoint_string
        };

        if let Some(key) = &input.key {
            paths.push(url_encode_path(key));
        }

        (host, format!("/{}", paths.join("/")))
    }

    /// Determines whether the configured signer is the V4 signer.
    fn is_v4_signer(&self) -> bool {
        self.options.signer.as_ref().type_id() == TypeId::of::<SignerV4>()
    }
}

// Configuration resolvers, private to the engine: they turn the user-facing
// `Config` into concrete option values during construction and are not part
// of the public API.

/// Resolves the endpoint from the configuration. A custom endpoint wins;
/// otherwise it is derived from the region and the endpoint-kind flags.
/// Returns `None` when neither is given, or when the value is not a URL.
fn resolve_endpoint(config: &Config) -> Option<String> {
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

    if endpoint.is_empty() || !is_valid_endpoint(&endpoint) {
        return None;
    }
    Some(endpoint)
}

/// Parses the resolved endpoint into the form the engine builds URLs from. An
/// unparsable string, which only a client-option modifier can set, yields
/// `None` and is reported when an operation is verified.
fn parse_endpoint(endpoint: Option<&str>) -> Option<Url> {
    endpoint.and_then(|endpoint| Url::parse(endpoint).ok())
}

/// Resolves the retryer: the configured one, else a `StandardRetryer`
/// carrying `config.retry_max_attempts` as its attempt limit. Always returns
/// a concrete retryer.
fn resolve_retryer(config: &Config) -> Arc<dyn Retryer> {
    if let Some(retryer) = &config.retryer {
        return retryer.clone();
    }
    let mut retryer = StandardRetryer::new();
    if let Some(max_attempts) = config.retry_max_attempts {
        retryer = retryer.with_max_attempts(max_attempts);
    }
    Arc::new(retryer)
}

struct FailedTransport(Arc<dyn Error + Send + Sync>);

#[async_trait::async_trait]
impl HttpTransport for FailedTransport {
    async fn send(
        &self,
        _request: &mut RequestMessage,
        _options: &RequestOptions,
    ) -> Result<ResponseMessage, Box<dyn Error + Send + Sync>> {
        Err(Box::new(ClientError::with_source(
            "InvalidConfiguration",
            "HTTP transport initialization failed",
            self.0.clone(),
        )))
    }
}

/// Resolves the HTTP transport: the configured one, else a new transport
/// built from the transport configuration.
fn resolve_http_transport(
    config: &Config,
) -> Result<Arc<dyn HttpTransport>, Box<dyn std::error::Error + Send + Sync>> {
    if let Some(http_transport) = &config.http_transport {
        return Ok(http_transport.clone());
    }

    // The proxy host is kept as it is and parsed by the transport, so an
    // unparsable value is rejected here.
    if let Some(proxy_host) = &config.proxy_host {
        Url::parse(proxy_host).map_err(|e| {
            ClientError::new(
                "InvalidConfiguration",
                &format!("invalid proxy host {}: {}", proxy_host, e),
            )
        })?;
    }

    let transport_config = TransportConfig {
        connect_timeout: config.connect_timeout,
        read_write_timeout: config.read_write_timeout,
        timeout: config.timeout,
        enabled_redirect: config.enabled_redirect,
        insecure_skip_verify: config.insecure_skip_verify,
        use_env_proxy: config.proxy_from_environment,
        all_proxy: config.proxy_host.clone(),
        ..Default::default()
    };

    Ok(Arc::new(ReqwestHttpTransport::from_config(
        &transport_config,
    )?))
}

/// Resolves the signer: the configured instance, else the one the configured
/// signature version names, defaulting to V4. Always returns a concrete signer.
fn resolve_signer(config: &Config) -> Arc<dyn Signer> {
    if let Some(signer) = &config.signer {
        return signer.clone();
    }

    match config.signature_version.unwrap_or(SignatureVersion::V4) {
        SignatureVersion::V1 => Arc::new(SignerV1 {}),
        SignatureVersion::V4 => Arc::new(SignerV4 {}),
    }
}

/// Resolves the deferred initialization error from the configuration. An empty
/// account id is left to the addressing hooks; a non-empty one must be digits
/// only, and any other value fails every operation the client runs.
fn resolve_init_error(config: &Config) -> Option<ClientError> {
    let account_id = config.account_id.as_deref().unwrap_or_default();
    if account_id.is_empty() || is_valid_account_id(account_id) {
        return None;
    }

    Some(ClientError::new(
        "IllegalArgument",
        &format!("invalid account id: {}, must be pure digits", account_id),
    ))
}

/// Resolves the URL style from the configuration flags: CName, Path,
/// VirtualHostedAlias or VirtualHosted. An IP endpoint forces path style.
fn resolve_url_style(config: &Config, endpoint: Option<&str>) -> UrlStyle {
    let mut url_style = if config.use_cname.unwrap_or(false) {
        UrlStyle::CName
    } else if config.use_path_style.unwrap_or(false) {
        UrlStyle::Path
    } else if config.use_virtual_hosted_alias.unwrap_or(false) {
        UrlStyle::VirtualHostedAlias
    } else {
        UrlStyle::VirtualHosted
    };

    // An IP endpoint carries no label to hold the bucket name. `host_str` of an
    // IPv6 endpoint keeps its brackets; `Url::host` reads both address families.
    let parsed = endpoint.and_then(|endpoint| Url::parse(endpoint).ok());
    if let Some(host) = parsed.as_ref().and_then(|url| url.host()) {
        if matches!(host, Host::Ipv4(_) | Host::Ipv6(_)) {
            url_style = UrlStyle::Path;
        }
    }
    url_style
}

/// Resolves the feature flags from the configuration, starting from the
/// defaults. A `disable_*` configuration field clears the flag it names.
fn resolve_feature_flags(config: &Config) -> FeatureFlags {
    let mut feature_flags = FeatureFlags::DEFAULT;
    if config.disable_clock_skew_correction.unwrap_or(false) {
        feature_flags &= !FeatureFlags::CORRECT_CLOCK_SKEW;
    }
    if config.disable_download_crc64_check.unwrap_or(false) {
        feature_flags &= !FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD;
    }
    if config.disable_upload_crc64_check.unwrap_or(false) {
        feature_flags &= !FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD;
    }
    if config.disable_auto_detect_mime_type.unwrap_or(false) {
        feature_flags &= !FeatureFlags::AUTO_DETECT_MIME_TYPE;
    }
    feature_flags
}

/// Resolves the user agent string from the configuration: a custom user
/// agent is appended to the default one.
fn resolve_user_agent(config: &Config) -> String {
    match config.user_agent.as_ref() {
        Some(user_agent) => format!("{}/{}", default_user_agent(), user_agent),
        None => default_user_agent().to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    use crate::transport::{RequestOptions, ResponseMessage};

    /// Never sends, always errors.
    struct NopTransport;

    #[async_trait]
    impl HttpTransport for NopTransport {
        async fn send(
            &self,
            _request: &mut RequestMessage,
            _options: &RequestOptions,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            Err("nop transport".into())
        }
    }

    #[test]
    fn engine_state_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ClientInnerOptions>();
        assert_send_sync::<ClientImpl>();
    }

    #[test]
    fn new_applies_fns_after_resolution() {
        let override_region: ClientOptionsFn = Arc::new(|opts: &mut ClientOptions| {
            opts.region = "cn-beijing".to_string();
        });
        let inner = ClientImpl::new(
            &Config::default().with_region("cn-hangzhou"),
            &[override_region],
        )
        .unwrap();
        assert_eq!(inner.options.region, "cn-beijing");
    }

    /// The resolved defaults after construction with only a region and
    /// anonymous credentials.
    #[test]
    fn default_configuration() {
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_credentials_provider(Arc::new(AnonymousCredentialsProvider::new()));
        let inner = ClientImpl::new(&config, &[]).unwrap();

        assert_eq!(inner.options.product, "oss");
        assert_eq!(inner.options.region, "cn-hangzhou");
        assert_eq!(
            inner.options.endpoint.as_ref().unwrap(),
            "https://oss-cn-hangzhou.aliyuncs.com"
        );
        assert_eq!(inner.options.url_style, UrlStyle::VirtualHosted);
        assert_eq!(inner.options.retryer.max_attempts(), 3);
        assert_eq!(
            inner.options.signer.as_ref().type_id(),
            TypeId::of::<SignerV4>()
        );
        assert!(inner.options.additional_headers.is_empty());
        assert_eq!(inner.inner_options.user_agent, default_user_agent());
    }

    /// `fns` may override the resolved product.
    #[test]
    fn config_product_set_via_fns() {
        let set_product: ClientOptionsFn = Arc::new(|opts: &mut ClientOptions| {
            opts.product = "oss-cloudbox".to_string();
        });
        let inner = ClientImpl::new(
            &Config::default().with_region("cn-hangzhou"),
            &[set_product],
        )
        .unwrap();

        assert_eq!(inner.options.product, "oss-cloudbox");
    }

    #[test]
    fn config_additional_headers() {
        let inner = ClientImpl::new(&Config::default().with_region("cn-hangzhou"), &[]).unwrap();
        assert!(inner.options.additional_headers.is_empty());

        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_additional_headers(vec!["key1".to_string(), "key2".to_string()]);
        let inner = ClientImpl::new(&config, &[]).unwrap();
        assert_eq!(inner.options.additional_headers, vec!["key1", "key2"]);
    }

    /// An unset log level leaves the client's logger silent; a configured one is
    /// taken as given.
    #[test]
    fn config_log_level_defaults_to_off() {
        let inner = ClientImpl::new(&Config::default().with_region("cn-hangzhou"), &[]).unwrap();
        assert_eq!(
            inner
                .inner_options
                .logger
                .as_ref()
                .expect("a client always has a logger")
                .level(),
            crate::log::LogLevel::Off
        );

        let inner = ClientImpl::new(
            &Config::default()
                .with_region("cn-hangzhou")
                .with_log_level(crate::log::LogLevel::Debug),
            &[],
        )
        .unwrap();
        assert_eq!(
            inner
                .inner_options
                .logger
                .as_ref()
                .expect("a client always has a logger")
                .level(),
            crate::log::LogLevel::Debug
        );
    }

    /// The configured transport is used as-is — the injection seam for mock
    /// transports.
    #[test]
    fn config_http_transport_is_used_as_is() {
        let transport: Arc<dyn HttpTransport> = Arc::new(NopTransport);
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_http_transport(transport.clone());
        let inner = ClientImpl::new(&config, &[]).unwrap();

        assert!(Arc::ptr_eq(&inner.options.http_transport, &transport));
    }

    /// A configured signer reaches the client options untouched, and the
    /// signature version is not consulted.
    #[test]
    fn config_signer_is_used_as_is() {
        let signer: Arc<dyn Signer> = Arc::new(crate::signer::NopSigner);
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_signature_version(SignatureVersion::V1)
            .with_signer(signer.clone());
        let inner = ClientImpl::new(&config, &[]).unwrap();

        assert!(Arc::ptr_eq(&inner.options.signer, &signer));
    }

    fn resolver_test_input() -> OperationInput {
        OperationInput {
            op_name: "GetObject".to_string(),
            method: http::Method::GET,
            bucket: Some("mybucket".to_string()),
            key: Some("key.txt".to_string()),
            ..Default::default()
        }
    }

    /// `timeout_only` replaces the budget the merge would carry, and a closed flag
    /// passes the options through untouched.
    #[test]
    fn timeout_only_replaces_the_merged_budget() {
        let inner = ClientImpl::new(&Config::default().with_region("cn-hangzhou"), &[]).unwrap();
        let input = resolver_test_input();

        let mut span_only = ExecuteContext::default();
        inner.apply_operation_options(
            &mut span_only,
            &input,
            &OperationOptions::default()
                .with_read_write_timeout(Duration::from_secs(3))
                .with_timeout(Duration::from_secs(30))
                .with_timeout_only(true),
        );
        assert_eq!(span_only.read_write_timeout, Some(Duration::MAX));
        assert_eq!(span_only.timeout, Some(Duration::from_secs(30)));

        let mut budgeted = ExecuteContext::default();
        inner.apply_operation_options(
            &mut budgeted,
            &input,
            &OperationOptions::default().with_read_write_timeout(Duration::from_secs(3)),
        );
        assert_eq!(budgeted.read_write_timeout, Some(Duration::from_secs(3)));
        assert!(budgeted.timeout.is_none());

        let mut unset = ExecuteContext::default();
        inner.apply_operation_options(&mut unset, &input, &OperationOptions::default());
        assert_eq!(unset.read_write_timeout, None);
    }

    /// Runs the apply steps with default options.
    fn apply_for_test(
        inner: &ClientImpl,
        input: &OperationInput,
    ) -> (RequestMessage, ExecuteContext) {
        let mut context = ExecuteContext::default();
        inner.apply_operation_options(&mut context, input, &OperationOptions::default());
        let request = inner
            .apply_operation_input(&mut context, input.clone())
            .unwrap();
        (request, context)
    }

    #[test]
    fn bucket_name_resolver_rewrites_signing_bucket_only() {
        let set_resolver: ClientOptionsFn = Arc::new(|opts: &mut ClientOptions| {
            opts.bucket_name_resolver = Some(Arc::new(|input: &OperationInput| {
                format!("{}-physical", input.bucket.clone().unwrap_or_default())
            }));
        });
        let inner = ClientImpl::new(
            &Config::default().with_region("cn-hangzhou"),
            &[set_resolver],
        )
        .unwrap();
        let input = resolver_test_input();

        let (request, context) = apply_for_test(&inner, &input);

        // Only signing sees the resolved name; the URL keeps the logical bucket.
        assert_eq!(
            context.signing_context.bucket.as_deref(),
            Some("mybucket-physical")
        );
        assert_eq!(
            request.uri,
            "https://mybucket.oss-cn-hangzhou.aliyuncs.com/key.txt"
        );
        assert_eq!(input.bucket.as_deref(), Some("mybucket"));
    }

    #[test]
    fn bucket_name_resolver_empty_result_signs_no_bucket() {
        let set_resolver: ClientOptionsFn = Arc::new(|opts: &mut ClientOptions| {
            opts.bucket_name_resolver = Some(Arc::new(|_: &OperationInput| String::new()));
        });
        let inner = ClientImpl::new(
            &Config::default().with_region("cn-hangzhou"),
            &[set_resolver],
        )
        .unwrap();

        let (_, context) = apply_for_test(&inner, &resolver_test_input());

        assert!(context.signing_context.bucket.is_none());
    }

    #[test]
    fn endpoint_provider_replaces_url_and_keeps_query() {
        let set_provider: ClientOptionsFn = Arc::new(|opts: &mut ClientOptions| {
            opts.endpoint_provider = Some(Arc::new(
                |input: &OperationInput| -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
                    Ok(format!(
                        "https://{}-alias.example.com/{}",
                        input.bucket.clone().unwrap_or_default(),
                        input.key.clone().unwrap_or_default()
                    ))
                },
            ));
        });
        let inner = ClientImpl::new(
            &Config::default().with_region("cn-hangzhou"),
            &[set_provider],
        )
        .unwrap();
        let mut input = resolver_test_input();
        input
            .parameters
            .insert("versionId".to_string(), "abc".to_string());

        let (request, _) = apply_for_test(&inner, &input);

        assert_eq!(
            request.uri.as_str(),
            "https://mybucket-alias.example.com/key.txt?versionId=abc"
        );
    }

    #[test]
    fn endpoint_provider_error_maps_to_illegal_argument() {
        let set_provider: ClientOptionsFn = Arc::new(|opts: &mut ClientOptions| {
            opts.endpoint_provider = Some(Arc::new(
                |_: &OperationInput| -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
                    Err(Box::new(ClientError::new(
                        "AccountIdNull",
                        "account id is null",
                    )))
                },
            ));
        });
        let inner = ClientImpl::new(
            &Config::default().with_region("cn-hangzhou"),
            &[set_provider],
        )
        .unwrap();

        let input = resolver_test_input();
        let mut context = ExecuteContext::default();
        inner.apply_operation_options(&mut context, &input, &OperationOptions::default());
        let err = match inner.apply_operation_input(&mut context, input) {
            Ok(_) => panic!("expected the endpoint provider error to surface"),
            Err(err) => err,
        };
        let client_error = err
            .downcast_ref::<ClientError>()
            .expect("expected ClientError");
        assert_eq!(client_error.code(), "IllegalArgument");
        assert!(
            client_error
                .message()
                .starts_with("EndpointProvider returns error, detail is ")
        );
        assert!(client_error.message().contains("account id is null"));
    }

    #[test]
    fn verify_operation_rejects_unset_endpoint() {
        let inner = ClientImpl::new(&Config::default(), &[]).unwrap();

        let err = inner.verify_operation(&resolver_test_input()).unwrap_err();

        let client_error = err
            .downcast_ref::<ClientError>()
            .expect("expected ClientError");
        assert_eq!(client_error.code(), "InvalidConfiguration");
        assert_eq!(client_error.message(), "endpoint is not set");
    }

    #[test]
    fn test_resolve_endpoint_with_custom_endpoint() {
        let config = Config::default().with_endpoint("https://custom-endpoint.com");

        let endpoint = resolve_endpoint(&config);

        assert_eq!(endpoint.unwrap(), "https://custom-endpoint.com");
    }

    #[test]
    fn test_resolve_endpoint_with_valid_region() {
        let config = Config::default().with_region("hangzhou");

        let endpoint = resolve_endpoint(&config);

        assert_eq!(endpoint.unwrap(), "https://oss-hangzhou.aliyuncs.com");
    }

    /// Internal endpoint variant.
    #[test]
    fn test_resolve_endpoint_with_internal_endpoint() {
        let config = Config::default()
            .with_region("cn-shanghai")
            .with_use_internal_endpoint(true);

        assert_eq!(
            resolve_endpoint(&config).unwrap(),
            "https://oss-cn-shanghai-internal.aliyuncs.com"
        );
    }

    /// Accelerate endpoint variant.
    #[test]
    fn test_resolve_endpoint_with_accelerate_endpoint() {
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_use_accelerate_endpoint(true);

        assert_eq!(
            resolve_endpoint(&config).unwrap(),
            "https://oss-accelerate.aliyuncs.com"
        );
    }

    /// Dual-stack endpoint variant.
    #[test]
    fn test_resolve_endpoint_with_dual_stack_endpoint() {
        let config = Config::default()
            .with_region("cn-shenzhen")
            .with_use_dual_stack_endpoint(true);

        assert_eq!(
            resolve_endpoint(&config).unwrap(),
            "https://cn-shenzhen.oss.aliyuncs.com"
        );
    }

    /// Disabling SSL switches the scheme.
    #[test]
    fn test_resolve_endpoint_with_disable_ssl() {
        let config = Config::default()
            .with_region("cn-shanghai")
            .with_disable_ssl(true);

        assert_eq!(
            resolve_endpoint(&config).unwrap(),
            "http://oss-cn-shanghai.aliyuncs.com"
        );
    }

    /// A custom endpoint keeps its port.
    #[test]
    fn test_resolve_endpoint_with_port() {
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_endpoint("http://oss-cn-shenzhen.aliyuncs.com:8080");

        let endpoint = resolve_endpoint(&config).unwrap();
        let url = parse_endpoint(Some(endpoint.as_str())).unwrap();
        assert_eq!(url.host_str(), Some("oss-cn-shenzhen.aliyuncs.com"));
        assert_eq!(url.port(), Some(8080));
        assert_eq!(url.scheme(), "http");
    }

    /// A custom endpoint keeps its authority even when it carries a path and
    /// query.
    #[test]
    fn test_resolve_endpoint_with_path_and_query() {
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_endpoint("https://oss-cn-shenzhen.aliyuncs.com:8080/path?key=123");

        let endpoint = resolve_endpoint(&config).unwrap();
        let url = parse_endpoint(Some(endpoint.as_str())).unwrap();
        assert_eq!(url.host_str(), Some("oss-cn-shenzhen.aliyuncs.com"));
        assert_eq!(url.port(), Some(8080));
        assert_eq!(url.scheme(), "https");
    }

    #[test]
    fn test_resolve_retryer_with_existing_retryer() {
        let config =
            Config::default().with_retryer(Arc::new(StandardRetryer::new().with_max_attempts(7)));

        let retryer = resolve_retryer(&config);

        assert_eq!(retryer.max_attempts(), 7);
    }

    #[test]
    fn test_resolve_retryer_without_existing_retryer() {
        let retryer = resolve_retryer(&Config::default());

        assert_eq!(retryer.max_attempts(), 3);
    }

    #[test]
    fn test_resolve_retryer_carries_config_max_attempts() {
        let config = Config::default().with_retry_max_attempts(5);

        let retryer = resolve_retryer(&config);

        assert_eq!(retryer.max_attempts(), 5);
    }

    #[test]
    fn test_resolve_http_transport_with_existing_http_transport() {
        let transport = ReqwestHttpTransport::from_config(&TransportConfig::default())
            .expect("transport from the default config");
        let config = Config::default().with_http_transport(Arc::new(transport));

        assert!(resolve_http_transport(&config).is_ok());
    }

    #[test]
    fn test_resolve_http_transport_without_existing_http_transport() {
        assert!(resolve_http_transport(&Config::default()).is_ok());
    }

    /// An unparsable proxy host fails resolution with an InvalidConfiguration
    /// error.
    #[test]
    fn test_resolve_http_transport_rejects_invalid_proxy_host() {
        let config = Config::default().with_proxy_host("not a valid url");

        let err = match resolve_http_transport(&config) {
            Ok(_) => panic!("expected the invalid proxy host to fail resolution"),
            Err(err) => err,
        };
        let client_error = err
            .downcast_ref::<ClientError>()
            .expect("expected ClientError");
        assert_eq!(client_error.code(), "InvalidConfiguration");
        assert!(client_error.message().contains("invalid proxy host"));
    }

    #[test]
    fn test_resolve_signer_defaults_to_v4() {
        let signer = resolve_signer(&Config::default());

        assert_eq!(signer.as_ref().type_id(), TypeId::of::<SignerV4>());
    }

    #[test]
    fn test_resolve_signer_with_v1_version() {
        let config = Config::default().with_signature_version(SignatureVersion::V1);

        let signer = resolve_signer(&config);

        assert_eq!(signer.as_ref().type_id(), TypeId::of::<SignerV1>());
    }

    /// A configured instance wins over the configured signature version.
    #[test]
    fn test_resolve_signer_with_custom_signer() {
        let signer: Arc<dyn Signer> = Arc::new(crate::signer::NopSigner);
        let config = Config::default()
            .with_signature_version(SignatureVersion::V1)
            .with_signer(signer.clone());

        let resolved = resolve_signer(&config);

        assert!(Arc::ptr_eq(&resolved, &signer));
    }

    #[test]
    fn test_resolve_url_style_with_cname() {
        let config = Config::default().with_use_cname(true);

        assert_eq!(resolve_url_style(&config, None), UrlStyle::CName);
    }

    #[test]
    fn test_resolve_url_style_with_path_style() {
        let config = Config::default().with_use_path_style(true);

        assert_eq!(resolve_url_style(&config, None), UrlStyle::Path);
    }

    #[test]
    fn test_resolve_url_style_with_virtual_hosted() {
        assert_eq!(
            resolve_url_style(&Config::default(), None),
            UrlStyle::VirtualHosted
        );
    }

    #[test]
    fn test_resolve_url_style_with_ip_endpoint() {
        let config = Config::default().with_endpoint("https://192.168.0.1");
        let endpoint = resolve_endpoint(&config); // resolve endpoint first

        assert_eq!(
            resolve_url_style(&config, endpoint.as_deref()),
            UrlStyle::Path
        );
    }

    /// A bracketed IPv6 host reads as an IP endpoint too.
    #[test]
    fn test_resolve_url_style_with_ipv6_endpoint() {
        let config = Config::default().with_endpoint("https://[2001:db8::1]:8080");
        let endpoint = resolve_endpoint(&config);

        assert_eq!(
            resolve_url_style(&config, endpoint.as_deref()),
            UrlStyle::Path
        );
    }

    /// A domain endpoint keeps the bucket in the host name.
    #[test]
    fn test_resolve_url_style_with_bracketed_domain() {
        let config = Config::default().with_endpoint("https://example.com");
        let endpoint = resolve_endpoint(&config);

        assert_eq!(
            resolve_url_style(&config, endpoint.as_deref()),
            UrlStyle::VirtualHosted
        );
    }

    #[test]
    fn test_resolve_url_style_with_virtual_hosted_alias() {
        let config = Config::default().with_use_virtual_hosted_alias(true);

        assert_eq!(
            resolve_url_style(&config, None),
            UrlStyle::VirtualHostedAlias
        );
    }

    /// The flag priority is CName, then Path, then the alias style.
    #[test]
    fn test_resolve_url_style_alias_loses_to_cname_and_path() {
        let config = Config::default()
            .with_use_virtual_hosted_alias(true)
            .with_use_path_style(true);

        assert_eq!(resolve_url_style(&config, None), UrlStyle::Path);

        let config = Config::default()
            .with_use_virtual_hosted_alias(true)
            .with_use_cname(true);

        assert_eq!(resolve_url_style(&config, None), UrlStyle::CName);
    }

    #[test]
    fn test_resolve_init_error() {
        assert!(resolve_init_error(&Config::default()).is_none());
        assert!(
            resolve_init_error(&Config::default().with_account_id("1234567890")).is_none(),
            "digits only"
        );
        assert!(
            resolve_init_error(&Config::default().with_account_id("")).is_none(),
            "an empty account id is left to the addressing hooks"
        );

        let error = resolve_init_error(&Config::default().with_account_id("bad-account"))
            .expect("expected an init error");

        assert_eq!(error.code(), "IllegalArgument");
        assert_eq!(
            error.message(),
            "invalid account id: bad-account, must be pure digits"
        );
    }

    #[test]
    fn test_resolve_feature_flags_with_disabled_download_crc64_check() {
        let config = Config::default().with_disable_download_crc64_check(true);

        let feature_flags = resolve_feature_flags(&config);

        assert!(!feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD));
        assert!(feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD));
    }

    #[test]
    fn test_resolve_feature_flags_with_disabled_upload_crc64_check() {
        let config = Config::default().with_disable_upload_crc64_check(true);

        let feature_flags = resolve_feature_flags(&config);

        assert!(!feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD));
        assert!(feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD));
    }

    #[test]
    fn test_resolve_feature_flags_with_disabled_clock_skew_correction() {
        let config = Config::default().with_disable_clock_skew_correction(true);

        let feature_flags = resolve_feature_flags(&config);

        assert!(!feature_flags.contains(FeatureFlags::CORRECT_CLOCK_SKEW));
        assert!(feature_flags.contains(FeatureFlags::AUTO_DETECT_MIME_TYPE));
    }

    #[test]
    fn test_resolve_feature_flags_default_all_enabled() {
        let feature_flags = resolve_feature_flags(&Config::default());

        assert!(feature_flags.contains(FeatureFlags::CORRECT_CLOCK_SKEW));
        assert!(feature_flags.contains(FeatureFlags::AUTO_DETECT_MIME_TYPE));
        assert!(feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD));
        assert!(feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD));
    }

    #[test]
    fn test_resolve_feature_flags_disable_multiple() {
        let config = Config::default()
            .with_disable_upload_crc64_check(true)
            .with_disable_download_crc64_check(true);

        let feature_flags = resolve_feature_flags(&config);

        assert!(!feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD));
        assert!(!feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD));
        assert!(feature_flags.contains(FeatureFlags::CORRECT_CLOCK_SKEW));
        assert!(feature_flags.contains(FeatureFlags::AUTO_DETECT_MIME_TYPE));
    }

    #[test]
    fn test_resolve_feature_flags_explicit_false_keeps_enabled() {
        let config = Config::default()
            .with_disable_upload_crc64_check(false)
            .with_disable_download_crc64_check(false);

        let feature_flags = resolve_feature_flags(&config);

        assert!(feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_UPLOAD));
        assert!(feature_flags.contains(FeatureFlags::ENABLE_CRC64_CHECK_DOWNLOAD));
    }

    #[test]
    fn test_resolve_user_agent_with_default_user_agent() {
        let config = Config::default();

        let user_agent = resolve_user_agent(&config);

        assert_eq!(user_agent, default_user_agent());
    }

    #[test]
    fn test_resolve_user_agent_with_custom_user_agent() {
        let config = Config::default().with_user_agent("CustomAgent/1.0");

        let user_agent = resolve_user_agent(&config);

        assert!(user_agent.starts_with("alibabacloud-rust-sdk-v2/"));
        assert!(user_agent.ends_with("/CustomAgent/1.0"));
    }

    #[tokio::test]
    async fn test_service_error_403() {
        use crate::client::Client;
        use crate::credential::StaticCredentialsProvider;
        use crate::log::LogLevel;
        use crate::models::ListBucketsRequest;

        match Client::new(
            &Config::default()
                .with_region("cn-hangzhou")
                .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
                    "wrong ak",
                    "wrong sk",
                    &[],
                )))
                .with_log_level(LogLevel::Debug),
        )
        .unwrap()
        .list_buckets(&ListBucketsRequest::default())
        .await
        {
            Ok(output) => panic!("Invoke operation should not succeed: {:?}", output),
            Err(err) => {
                let service_error = err
                    .downcast_ref::<crate::ServiceError>()
                    .expect("expected ServiceError");
                assert_eq!(service_error.status_code(), 403);
                assert!(!service_error.error_code().is_empty());
            }
        }
    }
}
