use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use reqwest::ClientBuilder;
use reqwest::Method;
use reqwest::StatusCode;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::{Deserialize, Serialize};
use tokio::time::sleep;

use crate::credential::{
    Credentials, CredentialsFetcherFunc, CredentialsProvider, new_credentials_fetcher_provider,
};

const ECS_RAM_CRED_URL: &str = "http://100.100.100.200/latest/meta-data/ram/security-credentials/";

/// The address the metadata service issues a session token at, through a `PUT` request.
const ECS_METADATA_TOKEN_URL: &str = "http://100.100.100.200/latest/api/token";

/// The token lifetime the provider asks for, in seconds: 6 hours.
const ECS_METADATA_TOKEN_TTL_SECONDS: u32 = 21600;

/// The header a metadata read carries the session token in.
const ECS_METADATA_TOKEN_HEADER: &str = "x-aliyun-ecs-metadata-token";

/// The header the token request carries the requested lifetime in.
///
/// A `PUT` that leaves it out, or asks for zero seconds, is answered with 400.
const ECS_METADATA_TOKEN_TTL_HEADER: &str = "x-aliyun-ecs-metadata-token-ttl-seconds";

/// The `metadata_mode` value that reads without a session token.
const METADATA_MODE_V1_ONLY: &str = "v1_only";

/// The `metadata_mode` value that reads with a session token and does not fall back.
const METADATA_MODE_V2_ONLY: &str = "v2_only";

/// The `metadata_mode` value that reads with a session token and falls back, which is also what
/// an empty or unrecognized mode reads as.
const METADATA_MODE_AUTO: &str = "auto";

/// Represents the credentials obtained from an ECS role.
///
/// The keys are the ones the reference implementations parse: `AccessKeyId`, `AccessKeySecret`,
/// `SecurityToken`, `Expiration`, `LastUpdated` and `Code`. The timestamps are RFC3339
/// (`2024-11-08T09:44:50Z`), and a timestamp that is absent or empty reads as `None`.
///
/// A rejected role is reported through `Code` with a 200 status rather than through an HTTP error.
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone)]
pub struct EcsRoleCredentials {
    /// The access key ID associated with the ECS role.
    #[serde(rename = "AccessKeyId")]
    pub access_key_id: Option<String>,
    /// The access key secret associated with the ECS role.
    #[serde(rename = "AccessKeySecret")]
    pub access_key_secret: Option<String>,
    /// The expiration time of the ECS role credentials, in RFC3339 form.
    #[serde(
        rename = "Expiration",
        default,
        deserialize_with = "empty_time_rfc3339_serde::deserialize"
    )]
    pub expiration: Option<DateTime<Utc>>,
    /// The security token associated with the ECS role.
    #[serde(rename = "SecurityToken")]
    pub security_token: Option<String>,
    /// The last updated time of the ECS role credentials, in RFC3339 form.
    #[serde(
        rename = "LastUpdated",
        default,
        deserialize_with = "empty_time_rfc3339_serde::deserialize"
    )]
    pub last_updated: Option<DateTime<Utc>>,
    /// The code associated with the ECS role credentials.
    #[serde(rename = "Code")]
    pub code: Option<String>,
}

/// Reads an RFC3339 timestamp that may be absent or rendered as `""`.
///
/// An absent value and `""` both read as `None`. A value that is present but unparseable is an
/// error carrying the offending text.
mod empty_time_rfc3339_serde {
    use serde::{Deserialize, Deserializer, de};

    use super::*;

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<DateTime<Utc>>, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Option::<String>::deserialize(deserializer)?;
        match value.as_deref() {
            None | Some("") => Ok(None),
            Some(value) => DateTime::parse_from_rfc3339(value)
                .map(|time| Some(time.into()))
                .map_err(|err| {
                    de::Error::custom(format!("failed to parse timestamp '{}': {}", value, err))
                }),
        }
    }
}

/// Represents a provider for ECS role credentials.
///
/// The metadata service is read according to `metadata_mode`, whose valid values are:
///
/// - `v1_only`: the reads carry no session token, and the token route is never asked.
/// - `v2_only`: every read carries a session token, obtained from the metadata service's token
///   route in the `x-aliyun-ecs-metadata-token` header, and a token that cannot be obtained is an
///   error.
/// - `auto`, the default: reads are attempted with such a token first, and a read is repeated
///   without one when the service hands out no token or refuses a read that carries it.
///
/// The comparison ignores case, and an unrecognized value reads as `auto`.
///
/// [`EcsRoleCredentialsProvider::new`] keeps the credentials it read and refreshes them before they
/// expire, so a call that finds them usable reads no metadata.
/// [`EcsRoleCredentialsProvider::new_without_refresh`] keeps nothing and reads the role name and the
/// credentials from the metadata service on every call.
///
/// Cloning a provider shares what it keeps.
#[derive(Clone)]
pub struct EcsRoleCredentialsProvider {
    /// The metadata service reader.
    inner: Arc<EcsRoleCredentialsProviderInner>,
    /// The provider that keeps what it read, which `new` sets and `new_without_refresh` leaves out.
    provider: Option<Arc<dyn CredentialsProvider>>,
}

impl std::fmt::Debug for EcsRoleCredentialsProvider {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EcsRoleCredentialsProvider")
            .finish_non_exhaustive()
    }
}

/// The metadata service reader, which keeps nothing between calls.
///
/// The two URLs it reads are the link-local addresses the metadata service answers on.
#[derive(Debug)]
struct EcsRoleCredentialsProviderInner {
    /// The RAM credential URL.
    ram_cred_url: String,
    /// The metadata session token URL.
    metadata_token_url: String,
    /// The RAM role.
    ram_role: String,
    /// The timeout duration for the request.
    timeout: Duration,
    /// The number of retries for the request.
    retries: usize,
    /// The mode the metadata service is read in, whose valid values the type-level description of
    /// [`EcsRoleCredentialsProvider`] lists.
    metadata_mode: String,
}

/// Options for configuring the ECS role credentials provider.
#[derive(Clone)]
pub struct EcsRoleCredentialsProviderOptions {
    /// The RAM role.
    pub ram_role: String,
    /// The timeout duration for the request.
    pub timeout: Duration,
    /// The number of retries for the request.
    pub retries: usize,
    /// The mode the metadata service is read in. Valid values are `v1_only`, `v2_only` and
    /// `auto`, which [`EcsRoleCredentialsProvider`] describes; the comparison ignores case, an
    /// unrecognized value reads as `auto`, and `auto` is the default.
    pub metadata_mode: String,
}

impl Default for EcsRoleCredentialsProviderOptions {
    fn default() -> Self {
        Self {
            ram_role: String::new(),
            timeout: Duration::from_secs(10),
            retries: 3,
            metadata_mode: METADATA_MODE_AUTO.to_string(),
        }
    }
}

#[async_trait::async_trait]
impl CredentialsProvider for EcsRoleCredentialsProviderInner {
    /// Retrieves the ECS role credentials.
    ///
    /// The role is read either from the `ram_role` field or from the metadata
    /// service, and the role addresses the credentials that are read back as
    /// `Credentials`. Both reads follow `metadata_mode`, and one session token
    /// covers both.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `Credentials` object if successful, or
    /// a `Box<dyn std::error::Error >` if an error occurs.
    async fn get_credentials(
        &self,
    ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
        let metadata_token = self.fetch_metadata_token().await?;
        let role = if self.ram_role.is_empty() {
            // The role name is not cached.
            self.get_role_from_metadata(metadata_token.as_deref())
                .await?
        } else {
            self.ram_role.clone()
        };
        let ecs_cred = self
            .get_credentials_from_metadata(&role, metadata_token.as_deref())
            .await?;

        Ok(Credentials {
            access_key_id: ecs_cred.access_key_id.unwrap_or_default(),
            access_key_secret: ecs_cred.access_key_secret.unwrap_or_default(),
            security_token: ecs_cred.security_token.unwrap_or_default(),
            expires: ecs_cred.expiration,
        })
    }
}

/// Wraps `inner` in the provider that keeps what it read, which refreshes through `inner`.
///
/// # Arguments
///
/// * `inner` - The metadata service reader to keep the credentials of.
/// * `refresh_duration` - How early a refresh starts.
/// * `expired_factor` - The share of the remaining lifetime treated as soon to expire.
fn refreshing(
    inner: Arc<EcsRoleCredentialsProviderInner>,
    refresh_duration: Option<Duration>,
    expired_factor: Option<f64>,
) -> Arc<dyn CredentialsProvider> {
    let fetcher = CredentialsFetcherFunc {
        func: Arc::new(move || {
            let inner = inner.clone();
            async move { inner.get_credentials().await }
        }),
    };

    Arc::new(new_credentials_fetcher_provider(
        Arc::new(fetcher),
        refresh_duration,
        expired_factor,
    ))
}

impl EcsRoleCredentialsProvider {
    /// Creates a new ECS role credentials provider, which keeps the credentials it read.
    ///
    /// The credentials are refreshed before they expire, so a call that finds them usable reads no
    /// metadata. Credentials read without an expiry time are kept without refresh.
    /// [`new_ecs_role_credentials_fetcher_provider`] is the same provider with the refresh
    /// parameters exposed.
    ///
    /// # Arguments
    ///
    /// * `opts` - The options for the ECS role credentials provider.
    ///
    /// # Returns
    ///
    /// A new ECS role credentials provider.
    pub fn new(opts: &EcsRoleCredentialsProviderOptions) -> Self {
        new_ecs_role_credentials_fetcher_provider(opts, None, None)
    }

    /// Creates a new ECS role credentials provider that keeps nothing.
    ///
    /// Every read of the role name and of the credentials goes to the metadata service.
    ///
    /// # Arguments
    ///
    /// * `opts` - The options for the ECS role credentials provider.
    ///
    /// # Returns
    ///
    /// A new ECS role credentials provider that reads on every call.
    pub fn new_without_refresh(opts: &EcsRoleCredentialsProviderOptions) -> Self {
        Self {
            inner: Arc::new(EcsRoleCredentialsProviderInner::new(opts)),
            provider: None,
        }
    }
}

#[async_trait::async_trait]
impl CredentialsProvider for EcsRoleCredentialsProvider {
    /// Retrieves the ECS role credentials from the keeper, or from the metadata service where there
    /// is none.
    async fn get_credentials(
        &self,
    ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
        match &self.provider {
            Some(provider) => provider.get_credentials().await,
            None => self.inner.get_credentials().await,
        }
    }
}

impl EcsRoleCredentialsProviderInner {
    /// The metadata reader the providers are built on.
    ///
    /// # Arguments
    ///
    /// * `opts` - The options for the ECS role credentials provider.
    fn new(opts: &EcsRoleCredentialsProviderOptions) -> Self {
        Self {
            ram_cred_url: ECS_RAM_CRED_URL.to_string(),
            metadata_token_url: ECS_METADATA_TOKEN_URL.to_string(),
            ram_role: opts.ram_role.clone(),
            timeout: opts.timeout,
            retries: opts.retries,
            metadata_mode: opts.metadata_mode.clone(),
        }
    }

    /// Sends an HTTP request to the specified URL.
    ///
    /// # Arguments
    ///
    /// * `method` - The HTTP method to use.
    /// * `url` - The URL to send the request to.
    /// * `headers` - The headers to send with the request.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `reqwest::Response` if the request is
    /// successful, or a `Box<dyn std::error::Error >` if an error occurs.
    async fn http_request(
        &self,
        method: Method,
        url: &str,
        headers: HeaderMap,
    ) -> Result<reqwest::Response, Box<dyn std::error::Error + Send + Sync>> {
        let client = ClientBuilder::new().timeout(self.timeout).build()?;

        let mut retry_count = 0;
        loop {
            match client
                .request(method.clone(), url)
                .headers(headers.clone())
                .send()
                .await
            {
                Ok(response) => return Ok(response),
                Err(err) => {
                    if retry_count >= self.retries {
                        return Err(err.into());
                    }
                    retry_count += 1;
                    sleep(Duration::from_millis(500)).await;
                }
            }
        }
    }

    /// Reads a metadata URL with a session token, or in the plain mode when the
    /// token is `None`.
    async fn http_get(
        &self,
        url: &str,
        metadata_token: Option<&str>,
    ) -> Result<reqwest::Response, Box<dyn std::error::Error + Send + Sync>> {
        let mut headers = HeaderMap::new();
        if let Some(metadata_token) = metadata_token {
            headers.insert(
                ECS_METADATA_TOKEN_HEADER,
                HeaderValue::from_str(metadata_token)?,
            );
        }
        self.http_request(Method::GET, url, headers).await
    }

    /// Whether the mode needs a session token.
    fn requires_metadata_token(&self) -> bool {
        self.metadata_mode
            .eq_ignore_ascii_case(METADATA_MODE_V2_ONLY)
    }

    /// Whether the mode reads without a session token.
    fn reads_without_metadata_token(&self) -> bool {
        self.metadata_mode
            .eq_ignore_ascii_case(METADATA_MODE_V1_ONLY)
    }

    /// Fetches the session token to read the metadata with.
    ///
    /// Returns `Ok(None)` when the mode asks for no token or the service hands out none. Only
    /// `v2_only` reports a missing token as an error. Neither error carries the response body.
    async fn fetch_metadata_token(
        &self,
    ) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        if self.reads_without_metadata_token() {
            return Ok(None);
        }

        let mut headers = HeaderMap::new();
        headers.insert(
            ECS_METADATA_TOKEN_TTL_HEADER,
            HeaderValue::from(ECS_METADATA_TOKEN_TTL_SECONDS),
        );

        let response = match self
            .http_request(Method::PUT, &self.metadata_token_url, headers)
            .await
        {
            Ok(response) => response,
            Err(err) => {
                if self.requires_metadata_token() {
                    return Err(format!("failed to fetch the ecs metadata token: {err}").into());
                }
                return Ok(None);
            }
        };
        let status = response.status();
        let body = response.text().await?;

        if status != StatusCode::OK {
            if self.requires_metadata_token() {
                return Err(format!(
                    "failed to fetch the ecs metadata token, resp.StatusCode: {status:?}"
                )
                .into());
            }
            return Ok(None);
        }
        if body.is_empty() {
            if self.requires_metadata_token() {
                return Err(
                    "failed to fetch the ecs metadata token, the response body is empty".into(),
                );
            }
            return Ok(None);
        }

        Ok(Some(body))
    }

    /// Reads a metadata URL, repeating the read without the session token when the service refuses
    /// it.
    ///
    /// A refusal is any non-success status: 401 for a token the instance does not accept, 403 for a
    /// read that carries no token on an instance that requires one.
    async fn metadata_get(
        &self,
        url: &str,
        metadata_token: Option<&str>,
    ) -> Result<reqwest::Response, Box<dyn std::error::Error + Send + Sync>> {
        let response = self.http_get(url, metadata_token).await?;
        if metadata_token.is_none()
            || self.requires_metadata_token()
            || response.status() == StatusCode::OK
        {
            return Ok(response);
        }
        self.http_get(url, None).await
    }

    /// Retrieves the ECS role from the metadata.
    ///
    /// # Arguments
    ///
    /// * `metadata_token` - The session token to read with, or `None` to read in
    ///   the plain mode.
    ///
    /// # Returns
    ///
    /// A `Result` containing the ECS role as a `String` if successful, or a
    /// `Box<dyn std::error::Error >` if an error occurs.
    async fn get_role_from_metadata(
        &self,
        metadata_token: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let response = self
            .metadata_get(&self.ram_cred_url, metadata_token)
            .await?;
        if response.status() != StatusCode::OK {
            return Err(format!(
                "failed to fetch ecs role name, resp.StatusCode: {:?}",
                response.status()
            )
            .into());
        }
        let role_name = response.text().await?;
        if role_name.is_empty() {
            return Err("ecs role name is empty".into());
        }
        Ok(role_name)
    }

    /// Retrieves the ECS role credentials from the metadata.
    ///
    /// # Arguments
    ///
    /// * `role` - The ECS role to retrieve credentials for.
    /// * `metadata_token` - The session token to read with, or `None` to read in
    ///   the plain mode.
    ///
    /// # Returns
    ///
    /// A `Result` containing the ECS role credentials as an
    /// `EcsRoleCredentials` struct if successful, or a `Box<dyn
    /// std::error::Error >` if an error occurs.
    async fn get_credentials_from_metadata(
        &self,
        role: &str,
        metadata_token: Option<&str>,
    ) -> Result<EcsRoleCredentials, Box<dyn std::error::Error + Send + Sync>> {
        let url = reqwest::Url::parse(&self.ram_cred_url)?;
        let url = url.join(role)?;

        let response = self.metadata_get(url.as_str(), metadata_token).await?;
        if response.status() != StatusCode::OK {
            return Err(format!(
                "failed to fetch ecs role credentials, resp.StatusCode: {:?}",
                response.status()
            )
            .into());
        }
        let body = response.text().await?;
        let ecs_cred: EcsRoleCredentials = serde_json::from_str(&body)?;

        if let Some(code) = &ecs_cred.code {
            if code.to_uppercase() != "SUCCESS" {
                return Err(format!("failed to fetch credentials, return code:{}", code).into());
            }
        }

        if ecs_cred
            .access_key_id
            .as_deref()
            .unwrap_or_default()
            .is_empty()
            || ecs_cred
                .access_key_secret
                .as_deref()
                .unwrap_or_default()
                .is_empty()
        {
            return Err(format!(
                "AccessKeyId or AccessKeySecret is empty, response body is '{}'",
                body
            )
            .into());
        }

        Ok(ecs_cred)
    }
}

/// Configures the RAM role for the ECS role credentials provider.
pub fn ecs_ram_role(ram_role: String) -> impl FnOnce(&mut EcsRoleCredentialsProviderOptions) {
    move |options: &mut EcsRoleCredentialsProviderOptions| {
        options.ram_role = ram_role;
    }
}

/// Creates a new ECS role credentials provider that keeps the credentials it read, with the refresh
/// parameters exposed.
///
/// This is what [`EcsRoleCredentialsProvider::new`] builds, with `refresh_duration` and
/// `expired_factor` in place of the defaults it passes.
pub fn new_ecs_role_credentials_fetcher_provider(
    opts: &EcsRoleCredentialsProviderOptions,
    refresh_duration: Option<Duration>,
    expired_factor: Option<f64>,
) -> EcsRoleCredentialsProvider {
    let inner = Arc::new(EcsRoleCredentialsProviderInner::new(opts));

    EcsRoleCredentialsProvider {
        provider: Some(refreshing(inner.clone(), refresh_duration, expired_factor)),
        inner,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_ROUTE: &str = "/latest/meta-data/ram/security-credentials/";
    const TOKEN_ROUTE: &str = "/latest/api/token";
    const METADATA_TOKEN: &str = "exampleMetadataToken";

    /// The HTML error page an instance answers a refused read with.
    const REFUSED_READ_BODY: &str =
        "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\"></html>";

    /// A successful credentials body: the six keys in this order, both timestamps at UTC second
    /// precision and `Code` `Success`.
    const SUCCESS_CREDENTIALS: &str = r#"{
        "AccessKeyId": "STS.exampleAccessKeyId",
        "AccessKeySecret": "exampleAccessKeySecret",
        "Expiration": "2024-11-08T09:44:50Z",
        "SecurityToken": "exampleSecurityToken",
        "LastUpdated": "2024-11-08T03:44:50Z",
        "Code": "Success"
    }"#;

    /// A rejected role: the keys stay filled, only `Code` says no and the status stays 200.
    const REJECTED_CREDENTIALS: &str = r#"{
        "AccessKeyId": "STS.exampleAccessKeyId",
        "AccessKeySecret": "exampleAccessKeySecret",
        "Expiration": "2024-11-08T09:44:50Z",
        "SecurityToken": "exampleSecurityToken",
        "Code": "Failed"
    }"#;

    /// The two bodies that carry no credential values: one without keys, one with every value
    /// empty. Neither reads as credentials.
    const EMPTY_OBJECT_CREDENTIALS: &str = "{}";
    const EMPTY_TIMESTAMP_CREDENTIALS: &str = r#"{
        "AccessKeyId": "",
        "AccessKeySecret": "",
        "Expiration": "",
        "SecurityToken": "",
        "LastUpdated": "",
        "Code": "Success"
    }"#;

    /// The route pattern the metadata service answers on: repeated slashes are
    /// tolerated and a trailing one is optional.
    fn route_pattern(route: &str) -> mockito::Matcher {
        let mut pattern = regex::Regex::new(r"/+")
            .unwrap()
            .replace_all(format!("/{route}/").as_str(), "/+") // match "//"
            .to_string();

        // replace tailing "/+" with "/*"
        pattern.replace_range(pattern.len() - 1.., "*");

        mockito::Matcher::Regex(format!("^{pattern}$")) // whole match
    }

    /// A server that answers both reads without a session token and leaves the token route unmocked.
    async fn mock_server(role: &str, body: Option<&str>) -> mockito::ServerGuard {
        let mut server = mockito::Server::new_async().await;

        server
            .mock("GET", route_pattern(BASE_ROUTE))
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(role)
            .create_async()
            .await;

        if let Some(body) = body {
            server
                .mock("GET", route_pattern(format!("{BASE_ROUTE}{role}").as_str()))
                .with_status(http::StatusCode::OK.as_u16().into())
                .with_body(body)
                .create_async()
                .await;
        }

        server
    }

    /// The metadata reader, aimed at `server` instead of the link-local metadata address.
    fn provider_for(server: &mockito::ServerGuard) -> EcsRoleCredentialsProviderInner {
        provider_with(server, METADATA_MODE_AUTO)
    }

    /// The same reader, reading the metadata in `metadata_mode`.
    fn provider_with(
        server: &mockito::ServerGuard,
        metadata_mode: &str,
    ) -> EcsRoleCredentialsProviderInner {
        let opts = EcsRoleCredentialsProviderOptions {
            ram_role: String::new(),
            metadata_mode: metadata_mode.to_string(),
            ..Default::default()
        };

        EcsRoleCredentialsProviderInner {
            ram_cred_url: format!("{}{}", server.url(), BASE_ROUTE),
            metadata_token_url: format!("{}{}", server.url(), TOKEN_ROUTE),
            ..EcsRoleCredentialsProviderInner::new(&opts)
        }
    }

    /// Mocks the token route for a service that hands out [`METADATA_TOKEN`]
    /// against the default lifetime.
    async fn serve_token(server: &mut mockito::ServerGuard) {
        server
            .mock("PUT", TOKEN_ROUTE)
            .match_header(
                ECS_METADATA_TOKEN_TTL_HEADER,
                ECS_METADATA_TOKEN_TTL_SECONDS.to_string().as_str(),
            )
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(METADATA_TOKEN)
            .create_async()
            .await;
    }

    /// Mocks the role list and the credentials of `role`. The reads answer to a
    /// request that carries the session token when `with_token` is set, and to
    /// one that does not carry it otherwise.
    async fn serve_reads(
        server: &mut mockito::ServerGuard,
        role: &str,
        body: &str,
        with_token: bool,
    ) {
        let token_matcher = if with_token {
            mockito::Matcher::from(METADATA_TOKEN)
        } else {
            mockito::Matcher::Missing
        };

        server
            .mock("GET", route_pattern(BASE_ROUTE))
            .match_header(ECS_METADATA_TOKEN_HEADER, token_matcher.clone())
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(role)
            .create_async()
            .await;

        server
            .mock("GET", route_pattern(format!("{BASE_ROUTE}{role}").as_str()))
            .match_header(ECS_METADATA_TOKEN_HEADER, token_matcher)
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(body)
            .create_async()
            .await;
    }

    /// Mocks both reads refusing the request with `status`, to a request that carries the session
    /// token when `with_token` is set and to one that does not carry it otherwise.
    async fn refuse_reads(
        server: &mut mockito::ServerGuard,
        role: &str,
        status: http::StatusCode,
        with_token: bool,
    ) {
        let token_matcher = if with_token {
            mockito::Matcher::from(METADATA_TOKEN)
        } else {
            mockito::Matcher::Missing
        };

        server
            .mock("GET", route_pattern(BASE_ROUTE))
            .match_header(ECS_METADATA_TOKEN_HEADER, token_matcher.clone())
            .with_status(status.as_u16().into())
            .with_body(REFUSED_READ_BODY)
            .create_async()
            .await;

        server
            .mock("GET", route_pattern(format!("{BASE_ROUTE}{role}").as_str()))
            .match_header(ECS_METADATA_TOKEN_HEADER, token_matcher)
            .with_status(status.as_u16().into())
            .with_body(REFUSED_READ_BODY)
            .create_async()
            .await;
    }

    #[test]
    fn test_ecs_role_credentials_parse_the_reference_payload() {
        let credentials: EcsRoleCredentials =
            serde_json::from_str(SUCCESS_CREDENTIALS).expect("the success body must parse");

        assert_eq!(
            credentials.access_key_id.as_deref(),
            Some("STS.exampleAccessKeyId")
        );
        assert_eq!(
            credentials.access_key_secret.as_deref(),
            Some("exampleAccessKeySecret")
        );
        assert_eq!(
            credentials.security_token.as_deref(),
            Some("exampleSecurityToken")
        );
        assert_eq!(
            credentials.expiration,
            DateTime::from_timestamp(1731059090, 0),
            "Expiration 2024-11-08T09:44:50Z"
        );
        assert_eq!(
            credentials.last_updated,
            DateTime::from_timestamp(1731037490, 0),
            "LastUpdated 2024-11-08T03:44:50Z"
        );
        assert_eq!(credentials.code.as_deref(), Some("Success"));
    }

    /// A key that a body leaves out reads as `None`.
    #[test]
    fn test_ecs_role_credentials_read_an_absent_key_as_none() {
        let credentials: EcsRoleCredentials =
            serde_json::from_str(REJECTED_CREDENTIALS).expect("the rejection body must parse");
        assert_eq!(credentials.last_updated, None);
        assert_eq!(credentials.code.as_deref(), Some("Failed"));
        assert_eq!(
            credentials.expiration,
            DateTime::from_timestamp(1731059090, 0),
            "the keys of a rejection stay filled"
        );

        let credentials: EcsRoleCredentials =
            serde_json::from_str(EMPTY_OBJECT_CREDENTIALS).expect("an empty object must parse");
        assert_eq!(credentials.access_key_id, None);
        assert_eq!(credentials.access_key_secret, None);
        assert_eq!(credentials.security_token, None);
        assert_eq!(credentials.expiration, None);
        assert_eq!(credentials.last_updated, None);
        assert_eq!(credentials.code, None);
    }

    /// An empty timestamp reads as `None`; an empty key value reads as written.
    #[test]
    fn test_ecs_role_credentials_read_an_empty_timestamp_as_none() {
        let credentials: EcsRoleCredentials = serde_json::from_str(EMPTY_TIMESTAMP_CREDENTIALS)
            .expect("the empty-timestamp body must parse");
        assert_eq!(credentials.expiration, None);
        assert_eq!(credentials.last_updated, None);
        assert_eq!(credentials.code.as_deref(), Some("Success"));
        assert_eq!(credentials.access_key_id.as_deref(), Some(""));
    }

    /// A timestamp that is present but unparseable is an error naming the offending text.
    #[test]
    fn test_ecs_role_credentials_report_an_unparseable_timestamp() {
        let err = serde_json::from_str::<EcsRoleCredentials>(
            r#"{"AccessKeyId":"ak","AccessKeySecret":"sk","Expiration":"not a time","Code":"Success"}"#,
        )
        .expect_err("a malformed timestamp is an error");
        let message = err.to_string();
        assert!(message.contains("not a time"), "{message}");
    }

    #[tokio::test]
    async fn test_get_role() {
        let role_name = "role_name";
        let mock_server = mock_server(role_name, None).await;

        let response = provider_for(&mock_server)
            .http_get(&format!("{}{}", mock_server.url(), BASE_ROUTE), None)
            .await
            .ok()
            .unwrap();

        assert_eq!(response.status(), reqwest::StatusCode::OK);
        assert_eq!(response.text().await.unwrap(), role_name)
    }

    /// In the hardened mode, the token route is read first and both reads carry the token.
    #[tokio::test]
    async fn test_get_credentials_reads_with_the_metadata_token() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        serve_token(&mut mock_server).await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, true).await;

        let credentials = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect("get_credentials failed");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
        assert_eq!(credentials.security_token, "exampleSecurityToken");
    }

    /// A service that does not issue a token leaves the reads token-free.
    #[tokio::test]
    async fn test_get_credentials_falls_back_to_the_plain_mode() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(reqwest::StatusCode::NOT_FOUND.as_u16().into())
            .create_async()
            .await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, false).await;

        let credentials = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect("get_credentials failed");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
    }

    /// A token request that hands out nothing leaves the fetch without a token.
    #[tokio::test]
    async fn test_get_credentials_reads_the_plain_mode_without_a_token_body() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body("")
            .create_async()
            .await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, false).await;

        let credentials = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect("get_credentials failed");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
    }

    /// A read refused with a token is repeated without one.
    #[tokio::test]
    async fn test_get_credentials_repeats_a_refused_read_without_the_token() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        serve_token(&mut mock_server).await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, false).await;
        refuse_reads(
            &mut mock_server,
            role_name,
            reqwest::StatusCode::UNAUTHORIZED,
            true,
        )
        .await;

        let credentials = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect("get_credentials failed");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
    }

    /// A read refused in both modes ends with the status of the token-free read.
    #[tokio::test]
    async fn test_get_credentials_reports_the_refusal_the_plain_mode_cannot_rescue() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        serve_token(&mut mock_server).await;
        refuse_reads(
            &mut mock_server,
            role_name,
            reqwest::StatusCode::UNAUTHORIZED,
            true,
        )
        .await;
        refuse_reads(
            &mut mock_server,
            role_name,
            reqwest::StatusCode::FORBIDDEN,
            false,
        )
        .await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("a read refused in both modes is an error");
        let message = err.to_string();
        assert!(message.contains("403"), "{message}");
        assert!(!message.contains("401"), "{message}");
    }

    /// A refused token request on an instance that requires a token ends with the status of the read.
    #[tokio::test]
    async fn test_get_credentials_reports_a_missing_token_on_an_instance_that_requires_one() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(reqwest::StatusCode::BAD_REQUEST.as_u16().into())
            .with_body(REFUSED_READ_BODY)
            .create_async()
            .await;
        refuse_reads(
            &mut mock_server,
            role_name,
            reqwest::StatusCode::FORBIDDEN,
            false,
        )
        .await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("no token and a required token do not resolve");
        assert!(err.to_string().contains("403"), "{err}");
    }

    /// In the `v2_only` mode, a token request that does not hand one out ends the fetch.
    #[tokio::test]
    async fn test_get_credentials_reports_the_token_failure_in_the_v2_only_mode() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(reqwest::StatusCode::NOT_FOUND.as_u16().into())
            .create_async()
            .await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, true).await;

        let err = provider_with(&mock_server, METADATA_MODE_V2_ONLY)
            .get_credentials()
            .await
            .expect_err("a missing token is an error");
        assert!(err.to_string().contains("metadata token"), "{err}");
    }

    /// A token request answered `200 OK` with no body hands out no token, and the `v2_only` mode
    /// ends the fetch instead of reading without one.
    #[tokio::test]
    async fn test_get_credentials_reports_the_empty_token_in_the_v2_only_mode() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body("")
            .create_async()
            .await;
        let without_token = mock_server
            .mock(
                "GET",
                mockito::Matcher::Regex(r"^/latest/meta-data/ram/security-credentials/.*$".into()),
            )
            .match_header(ECS_METADATA_TOKEN_HEADER, mockito::Matcher::Missing)
            .expect(0)
            .create_async()
            .await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, true).await;

        let err = provider_with(&mock_server, METADATA_MODE_V2_ONLY)
            .get_credentials()
            .await
            .expect_err("an empty token is no token");
        assert!(err.to_string().contains("empty"), "{err}");
        without_token.assert();
    }

    /// The error of a refused token request names the status and not the body.
    #[tokio::test]
    async fn test_fetch_metadata_token_does_not_report_the_response_body() {
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(reqwest::StatusCode::BAD_REQUEST.as_u16().into())
            .with_body("do-not-log-me")
            .create_async()
            .await;

        let err = provider_with(&mock_server, METADATA_MODE_V2_ONLY)
            .fetch_metadata_token()
            .await
            .expect_err("400 is an error");
        assert!(err.to_string().contains("400"), "{err}");
        assert!(!err.to_string().contains("do-not-log-me"), "{err}");
    }

    /// The `v1_only` mode never reaches the token route.
    #[tokio::test]
    async fn test_get_credentials_skips_the_token_request_in_the_v1_only_mode() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        let token_mock = mock_server
            .mock("PUT", TOKEN_ROUTE)
            .expect(0)
            .create_async()
            .await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, false).await;

        let credentials = provider_with(&mock_server, METADATA_MODE_V1_ONLY)
            .get_credentials()
            .await
            .expect("get_credentials failed");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
        token_mock.assert();
    }

    /// An unrecognized mode reads as `auto`.
    #[tokio::test]
    async fn test_metadata_mode_reads_as_auto_when_unrecognized() {
        let role_name = "role_name";
        let mut mock_server = mockito::Server::new_async().await;
        let token_mock = mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(reqwest::StatusCode::NOT_FOUND.as_u16().into())
            .create_async()
            .await;
        serve_reads(&mut mock_server, role_name, SUCCESS_CREDENTIALS, false).await;

        let credentials = provider_with(&mock_server, "hardened")
            .get_credentials()
            .await
            .expect("an unrecognized mode must still read the credentials");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
        token_mock.assert();
    }

    /// The mode comparison ignores case.
    #[tokio::test]
    async fn test_metadata_mode_ignores_case() {
        let mut mock_server = mockito::Server::new_async().await;
        mock_server
            .mock("PUT", TOKEN_ROUTE)
            .with_status(reqwest::StatusCode::NOT_FOUND.as_u16().into())
            .create_async()
            .await;

        let err = provider_with(&mock_server, "V2_Only")
            .fetch_metadata_token()
            .await
            .expect_err("an uppercase v2_only still requires a token");
        assert!(err.to_string().contains("metadata token"), "{err}");
    }

    /// The whole path against the reference response: role name from the base
    /// route, credentials from `<base>/<role>`, handed over as `Credentials`.
    #[tokio::test]
    async fn test_get_credentials_reads_the_reference_response() {
        let role_name = "role_name";
        let mock_server = mock_server(role_name, Some(SUCCESS_CREDENTIALS)).await;

        let credentials = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect("get_credentials failed");

        assert_eq!(credentials.access_key_id, "STS.exampleAccessKeyId");
        assert_eq!(credentials.access_key_secret, "exampleAccessKeySecret");
        assert_eq!(credentials.security_token, "exampleSecurityToken");
        assert_eq!(
            credentials.expires,
            DateTime::from_timestamp(1731059090, 0),
            "the expiration must survive the metadata timestamp"
        );
        assert!(
            credentials.expired(),
            "the sample expired in 2024, and the expiry check must see that"
        );
    }

    /// A rejected role is reported through `Code` of a body read with a 200 status.
    #[tokio::test]
    async fn test_get_credentials_reports_a_failed_code() {
        let role_name = "role_name";
        let mock_server = mock_server(role_name, Some(REJECTED_CREDENTIALS)).await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("a Failed code is an error");
        assert!(err.to_string().contains("Failed"), "{err}");
    }

    /// A body that is not a usable credentials object — an error page read with a 200, a `null`,
    /// or an object without the keys — is an error.
    #[tokio::test]
    async fn test_get_credentials_reports_a_body_without_usable_keys() {
        for body in [
            "<html><body>Bad Gateway</body></html>",
            "null",
            EMPTY_OBJECT_CREDENTIALS,
        ] {
            let role_name = "role_name";
            let mock_server = mock_server(role_name, Some(body)).await;

            let err = provider_for(&mock_server)
                .get_credentials()
                .await
                .expect_err("a body without the keys is not credentials");
            assert!(
                !err.to_string().is_empty(),
                "{body} produced an empty error"
            );
        }
    }

    /// An unknown role is answered with 404 and an HTML body.
    #[tokio::test]
    async fn test_get_credentials_reports_an_unreachable_role() {
        let role_name = "role_name";
        let mut mock_server = mock_server(role_name, None).await;
        mock_server
            .mock(
                "GET",
                mockito::Matcher::Regex(format!("^{}{}$", BASE_ROUTE, role_name)),
            )
            .with_status(reqwest::StatusCode::NOT_FOUND.as_u16().into())
            .with_body(REFUSED_READ_BODY)
            .create_async()
            .await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("a 404 is an error");
        assert!(err.to_string().contains("404"), "{err}");
    }

    /// A body without the keys is rejected with the response text.
    #[tokio::test]
    async fn test_get_credentials_requires_the_keys() {
        let role_name = "role_name";
        let body = r#"{"Code": "Success", "SecurityToken": "token"}"#;
        let mock_server = mock_server(role_name, Some(body)).await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("an empty AccessKeyId is an error");
        assert!(err.to_string().contains("AccessKeyId"), "{err}");
    }

    /// Mocks the token route and both reads of the hardened mode, and expects each of the three to
    /// be reached `reads` times. The mocks are returned for the caller to assert.
    async fn serve_metadata_routes(
        server: &mut mockito::ServerGuard,
        role: &str,
        body: &str,
        reads: usize,
    ) -> Vec<mockito::Mock> {
        let token = server
            .mock("PUT", TOKEN_ROUTE)
            .match_header(
                ECS_METADATA_TOKEN_TTL_HEADER,
                ECS_METADATA_TOKEN_TTL_SECONDS.to_string().as_str(),
            )
            .expect(reads)
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(METADATA_TOKEN)
            .create_async()
            .await;

        let roles = server
            .mock("GET", route_pattern(BASE_ROUTE))
            .match_header(ECS_METADATA_TOKEN_HEADER, METADATA_TOKEN)
            .expect(reads)
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(role)
            .create_async()
            .await;

        let credentials = server
            .mock("GET", route_pattern(format!("{BASE_ROUTE}{role}").as_str()))
            .match_header(ECS_METADATA_TOKEN_HEADER, METADATA_TOKEN)
            .expect(reads)
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(body)
            .create_async()
            .await;

        vec![token, roles, credentials]
    }

    /// A credentials body whose `Expiration` is an hour from now.
    fn credentials_expiring_later() -> String {
        let hour = chrono::Duration::hours(1);

        format!(
            r#"{{
        "AccessKeyId": "STS.exampleAccessKeyId",
        "AccessKeySecret": "exampleAccessKeySecret",
        "Expiration": "{}",
        "SecurityToken": "exampleSecurityToken",
        "LastUpdated": "{}",
        "Code": "Success"
    }}"#,
            (Utc::now() + hour).format("%Y-%m-%dT%H:%M:%SZ"),
            Utc::now().format("%Y-%m-%dT%H:%M:%SZ"),
        )
    }

    /// The provider [`EcsRoleCredentialsProvider::new`] builds, reading from `server`.
    fn keeping_provider_for(server: &mockito::ServerGuard) -> EcsRoleCredentialsProvider {
        let inner = Arc::new(provider_for(server));

        EcsRoleCredentialsProvider {
            inner: inner.clone(),
            provider: Some(refreshing(inner, None, None)),
        }
    }

    /// The provider [`EcsRoleCredentialsProvider::new_without_refresh`] builds, reading from
    /// `server`.
    fn without_refresh_provider_for(server: &mockito::ServerGuard) -> EcsRoleCredentialsProvider {
        EcsRoleCredentialsProvider {
            inner: Arc::new(provider_for(server)),
            provider: None,
        }
    }

    /// Two calls of the keeping provider reach the token route and both reads once, and answer the
    /// same credentials.
    #[tokio::test]
    async fn test_new_keeps_the_credentials_it_read() {
        let mut mock_server = mockito::Server::new_async().await;
        let role_name = "role_name";
        let body = credentials_expiring_later();
        let mocks = serve_metadata_routes(&mut mock_server, role_name, &body, 1).await;

        let provider = keeping_provider_for(&mock_server);

        let first = provider
            .get_credentials()
            .await
            .expect("the provider reads the metadata service");
        let second = provider
            .get_credentials()
            .await
            .expect("the provider keeps what it read");

        assert_eq!(first.access_key_id, second.access_key_id);
        assert_eq!(first.security_token, second.security_token);

        for mock in &mocks {
            mock.assert();
        }
    }

    /// Two calls of the provider that keeps nothing reach the same three routes twice.
    #[tokio::test]
    async fn test_new_without_refresh_reads_the_metadata_on_every_call() {
        let mut mock_server = mockito::Server::new_async().await;
        let role_name = "role_name";
        let body = credentials_expiring_later();
        let mocks = serve_metadata_routes(&mut mock_server, role_name, &body, 2).await;

        let provider = without_refresh_provider_for(&mock_server);

        provider
            .get_credentials()
            .await
            .expect("the provider reads the metadata service");
        provider
            .get_credentials()
            .await
            .expect("the provider reads it again");

        for mock in &mocks {
            mock.assert();
        }
    }

    /// Reads the metadata service of the instance the test runs on in `metadata_mode`, keeping
    /// nothing. An assertion failure names the mode rather than the credentials.
    async fn credentials_of_this_instance(metadata_mode: &str) -> Credentials {
        let opts = EcsRoleCredentialsProviderOptions {
            metadata_mode: metadata_mode.to_string(),
            ..Default::default()
        };

        let credentials = EcsRoleCredentialsProvider::new_without_refresh(&opts)
            .get_credentials()
            .await
            .unwrap_or_else(|err| panic!("{metadata_mode} mode failed: {err}"));

        assert!(
            credentials.has_keys(),
            "{metadata_mode} mode produced no keys"
        );
        assert!(
            !credentials.security_token.is_empty(),
            "{metadata_mode} mode produced no security token"
        );
        assert!(
            credentials
                .expires
                .is_some_and(|expires| expires > Utc::now()),
            "{metadata_mode} mode produced credentials that are not valid now"
        );
        assert!(
            !credentials.expired(),
            "{metadata_mode} mode produced expired credentials"
        );

        credentials
    }

    /// The `auto` mode reads the metadata service whichever mode the instance is in.
    #[tokio::test]
    #[ignore = "needs an ECS instance that has a RAM role attached"]
    async fn test_get_credentials_reads_this_instance_in_the_auto_mode() {
        credentials_of_this_instance(METADATA_MODE_AUTO).await;
    }

    /// The `v2_only` mode reads this instance's metadata service with a session token.
    #[tokio::test]
    #[ignore = "needs an ECS instance that has a RAM role attached"]
    async fn test_get_credentials_reads_this_instance_in_the_v2_only_mode() {
        credentials_of_this_instance(METADATA_MODE_V2_ONLY).await;
    }

    /// On an instance whose metadata is hardened-only, the token-free read is answered with 403, and
    /// the mode never reaches the token route, so the error names 403 and not a token failure.
    #[tokio::test]
    #[ignore = "needs an ECS instance whose metadata service is switched to the hardened-only mode"]
    async fn test_get_credentials_reports_the_read_the_v1_only_mode_cannot_make() {
        let opts = EcsRoleCredentialsProviderOptions {
            metadata_mode: METADATA_MODE_V1_ONLY.to_string(),
            ..Default::default()
        };

        let err = EcsRoleCredentialsProvider::new_without_refresh(&opts)
            .get_credentials()
            .await
            .expect_err("a hardened-only instance refuses a token-free read");
        let message = err.to_string();
        assert!(message.contains("403"), "{message}");
        assert!(!message.contains("metadata token"), "{message}");
    }

    /// On this instance, a second call of the default provider answers the same credentials.
    #[tokio::test]
    #[ignore = "needs an ECS instance that has a RAM role attached"]
    async fn test_new_keeps_the_credentials_of_this_instance() {
        let opts = EcsRoleCredentialsProviderOptions::default();
        let provider = EcsRoleCredentialsProvider::new(&opts);

        let first = provider
            .get_credentials()
            .await
            .expect("the fetcher reads this instance's metadata service");
        assert!(first.has_keys(), "the fetcher produced no keys");
        assert!(!first.expired(), "the fetcher produced expired credentials");

        let second = provider
            .get_credentials()
            .await
            .expect("the fetcher keeps what it read");
        assert_eq!(first.access_key_id, second.access_key_id);
        assert_eq!(first.security_token, second.security_token);
    }
}
