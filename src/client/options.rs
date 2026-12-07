use std::sync::Arc;

use crate::credential::CredentialsProvider;
use crate::retry::Retryer;
use crate::signer::Signer;
use crate::transport::HttpTransport;
use crate::{FeatureFlags, OperationInput, UrlStyle};

/// Rewrites the bucket name a client signs with, for clients whose buckets
/// live in a special namespace. The URL is unaffected; pair it with an
/// [`EndpointProvider`] when the host must change. An empty result means no
/// resolution applies (the signature covers no bucket).
pub type BucketNameResolver = Arc<dyn Fn(&OperationInput) -> String + Send + Sync>;

/// Builds an operation's complete URL (`scheme://host/path`, with the key
/// already escaped), fully replacing the default host/path construction; the
/// URL style is not consulted while one is set. The client appends the query
/// string and signs the result.
#[allow(clippy::type_complexity)]
pub type EndpointProvider = Arc<
    dyn Fn(&OperationInput) -> Result<String, Box<dyn std::error::Error + Send + Sync>>
        + Send
        + Sync,
>;

/// Resolved options used internally by `ClientImpl`, the counterpart of the
/// user-facing [`crate::config::Config`].
///
/// Every resolved field carries a concrete value after construction
/// (`retryer`, `signer` and `http_transport` are always present);
/// `ClientOptionsFn`s may replace them but cannot unset them. `endpoint` and
/// `credentials_provider` are optional (no region/endpoint given; anonymous
/// access); `bucket_name_resolver` and `endpoint_provider` are optional
/// addressing hooks (unset = standard addressing). Per-operation knobs (retry
/// attempts, read/write timeout, auth method, response handlers) live on
/// [`crate::OperationOptions`] / operation metadata, not here.
#[allow(clippy::type_complexity)]
#[derive(Clone)]
pub struct ClientOptions {
    pub product: String,
    pub region: String,
    /// The endpoint of the service, given as a URL string with its scheme,
    /// e.g. `https://oss-cn-hangzhou.aliyuncs.com`. `None` means the client has
    /// no endpoint and every operation fails as a configuration error.
    pub endpoint: Option<String>,
    pub retryer: Arc<dyn Retryer>,
    pub signer: Arc<dyn Signer>,
    pub credentials_provider: Option<Arc<dyn CredentialsProvider>>,
    pub http_transport: Arc<dyn HttpTransport>,
    pub url_style: UrlStyle,
    pub feature_flags: FeatureFlags,
    pub additional_headers: Vec<String>,
    pub bucket_name_resolver: Option<BucketNameResolver>,
    pub endpoint_provider: Option<EndpointProvider>,
}

/// A functional option that customizes [`ClientOptions`] during client
/// construction.
///
/// The entries are applied in order after the configuration is resolved and
/// can override any resolved client option.
pub type ClientOptionsFn = Arc<dyn Fn(&mut ClientOptions) + Send + Sync>;
