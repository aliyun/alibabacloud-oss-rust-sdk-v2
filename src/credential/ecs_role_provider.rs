use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};

use reqwest::ClientBuilder;
use serde::{Deserialize, Serialize};
use tokio::time::sleep;

use crate::credential::{
    new_credentials_fetcher_provider, Credentials, CredentialsFetcher, CredentialsProvider,
};

const ECS_RAM_CRED_URL: &str = "http://100.100.100.200/latest/meta-data/ram/security-credentials/";

/// Represents the credentials obtained from an ECS role.
///
/// The body documented by the metadata service carries `AccessKeyId`,
/// `AccessKeySecret`, `SecurityToken`, `Expiration`, `LastUpdated` and `Code`,
/// with the timestamps in RFC3339 (`2024-11-08T09:44:50Z`). A rejected role is
/// reported through `Code` instead of an HTTP error, and the remaining values
/// are then either absent or empty, so both spellings read as `None`.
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
/// Both spellings mean "not present" here, so a rejected role reaches the
/// `Code` check instead of failing as malformed JSON. A value that is present
/// but unparseable is still an error, reported with the offending text.
mod empty_time_rfc3339_serde {
    use serde::{de, Deserialize, Deserializer};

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
/// Requests go to the metadata service in its plain mode, without the
/// `X-aliyun-ecs-metadata-token` that the hardened mode requires. An instance
/// configured for hardened-mode-only metadata answers every request with
/// `403 Forbidden`, which this provider reports as a fetch error.
#[derive(Debug)]
pub struct EcsRoleCredentialsProvider {
    /// The RAM credential URL.
    pub ram_cred_url: String,
    /// The RAM role.
    pub ram_role: String,
    /// The timeout duration for the request.
    pub timeout: Duration,
    /// The number of retries for the request.
    pub retries: usize,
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
}

impl Default for EcsRoleCredentialsProviderOptions {
    fn default() -> Self {
        Self {
            ram_role: String::new(),
            timeout: Duration::from_secs(10),
            retries: 3,
        }
    }
}

#[async_trait::async_trait]
impl CredentialsProvider for EcsRoleCredentialsProvider {
    /// Retrieves the ECS role credentials.
    ///
    /// This method is used to retrieve the credentials for an ECS role. It
    /// first checks if the `ram_role` field is empty. If it is empty, it
    /// calls the `get_role_from_metadata` method to fetch the role from the
    /// metadata. Otherwise, it uses the `ram_role` field directly. After
    /// obtaining the role, it calls the `get_credentials_from_metadata` method
    /// to get the ECS credentials. Finally, it constructs a `Credentials`
    /// object with the obtained credentials and returns it.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `Credentials` object if successful, or
    /// a `Box<dyn std::error::Error >` if an error occurs.
    async fn get_credentials(
        &self,
    ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
        let role = if self.ram_role.is_empty() {
            self.get_role_from_metadata().await? // Notice: cannot update
                                                 // self.ram_role for a
                                                 // immutable self
        } else {
            self.ram_role.clone()
        };
        let ecs_cred = self.get_credentials_from_metadata(&role).await?;

        Ok(Credentials {
            access_key_id: ecs_cred.access_key_id.unwrap_or_default(),
            access_key_secret: ecs_cred.access_key_secret.unwrap_or_default(),
            security_token: ecs_cred.security_token.unwrap_or_default(),
            expires: ecs_cred.expiration,
        })
    }
}

impl EcsRoleCredentialsProvider {
    /// Creates a new ECS role credentials provider without refreshing the
    /// credentials.
    ///
    /// # Arguments
    ///
    /// * `opts` - The options for the ECS role credentials provider.
    ///
    /// # Returns
    ///
    /// A new ECS role credentials provider.
    pub fn new_without_refresh(opts: &EcsRoleCredentialsProviderOptions) -> Self {
        Self {
            ram_cred_url: ECS_RAM_CRED_URL.to_string(),
            ram_role: opts.ram_role.clone(),
            timeout: opts.timeout,
            retries: opts.retries,
        }
    }

    /// Creates a new ECS role credentials provider.
    ///
    /// # Arguments
    ///
    /// * `_opts` - The options for the ECS role credentials provider.
    ///
    /// # Remarks
    ///
    /// This function is currently not implemented and will panic with a
    /// "waiting for CredentialsFetcherFunc" message.
    #[allow(clippy::new_ret_no_self)]
    pub fn new(_opts: &EcsRoleCredentialsProviderOptions) {
        todo!("waiting for CredentialsFetcherFunc");
    }

    /// Sends an HTTP GET request to the specified URL.
    ///
    /// # Arguments
    ///
    /// * `url` - The URL to send the GET request to.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `reqwest::Response` if the request is
    /// successful, or a `Box<dyn std::error::Error >` if an error occurs.
    async fn http_get(
        &self,
        url: &str,
    ) -> Result<reqwest::Response, Box<dyn std::error::Error + Send + Sync>> {
        let client = ClientBuilder::new().timeout(self.timeout).build()?;

        let mut retry_count = 0;
        loop {
            match client.get(url).send().await {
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

    /// Updates the ECS role.
    ///
    /// # Arguments
    ///
    /// * `role` - An optional new role to update to. If `None`, the role will
    ///   be retrieved from the metadata.
    ///
    /// # Returns
    ///
    /// A `Result` containing the updated role as a `String` if successful, or a
    /// `Box<dyn std::error::Error >` if an error occurs.
    #[allow(unused)]
    async fn update_role(
        &mut self,
        role: Option<String>,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(role) = role {
            self.ram_role = role;
        } else {
            self.ram_role = self.get_role_from_metadata().await?;
        }

        Ok(self.ram_role.clone())
    }

    /// Retrieves the ECS role from the metadata.
    ///
    /// # Returns
    ///
    /// A `Result` containing the ECS role as a `String` if successful, or a
    /// `Box<dyn std::error::Error >` if an error occurs.
    async fn get_role_from_metadata(
        &self,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        //TODO retry
        let response = self.http_get(&self.ram_cred_url).await?;
        if response.status() != reqwest::StatusCode::OK {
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
    ///
    /// # Returns
    ///
    /// A `Result` containing the ECS role credentials as an
    /// `EcsRoleCredentials` struct if successful, or a `Box<dyn
    /// std::error::Error >` if an error occurs.
    async fn get_credentials_from_metadata(
        &self,
        role: &str,
    ) -> Result<EcsRoleCredentials, Box<dyn std::error::Error + Send + Sync>> {
        let url = reqwest::Url::parse(&self.ram_cred_url)?;
        let url = url.join(role)?;

        let response = self.http_get(url.as_str()).await?;
        if response.status() != reqwest::StatusCode::OK {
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

pub fn new_ecs_role_credentials_fetcher_provider(
    opts: &EcsRoleCredentialsProviderOptions,
    refresh_duration: Option<Duration>,
    expired_factor: Option<f64>,
) -> impl CredentialsProvider {
    struct EcsRoleCredentialsFetcher {
        opts: EcsRoleCredentialsProviderOptions,
    }

    impl EcsRoleCredentialsFetcher {
        pub fn new(opts: &EcsRoleCredentialsProviderOptions) -> Self {
            Self { opts: opts.clone() }
        }
    }

    #[async_trait::async_trait]
    impl CredentialsFetcher for EcsRoleCredentialsFetcher {
        async fn fetch(&self) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
            EcsRoleCredentialsProvider::new_without_refresh(&self.opts)
                .get_credentials()
                .await
        }
    }

    new_credentials_fetcher_provider(
        Arc::new(EcsRoleCredentialsFetcher::new(opts)),
        refresh_duration,
        expired_factor,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE_ROUTE: &str = "/latest/meta-data/ram/security-credentials/";

    /// The body the ECS metadata service returns for
    /// `ram/security-credentials/[role-name]`, copied from the instance
    /// metadata documentation (and matching the payload the Go SDK mocks).
    /// Both timestamps are UTC with second precision: no fractional part and no
    /// numeric offset, so they must parse as written.
    const DOCUMENTED_CREDENTIALS: &str = r#"{
        "AccessKeyId": "STS.exampleAccessKeyId",
        "AccessKeySecret": "exampleAccessKeySecret",
        "Expiration": "2024-11-08T09:44:50Z",
        "SecurityToken": "exampleSecurityToken",
        "LastUpdated": "2024-11-08T03:44:50Z",
        "Code": "Success"
    }"#;

    /// The same keys after the role was rejected: the service signals through
    /// `Code` and empties the values, which the documentation does not spell out
    /// beyond that, so both empty and absent are read as "not present".
    const REJECTED_CREDENTIALS: &str = r#"{
        "AccessKeyId": "",
        "AccessKeySecret": "",
        "Expiration": "",
        "SecurityToken": "",
        "LastUpdated": "",
        "Code": "Failure"
    }"#;

    async fn mock_server(role: &str, body: Option<&str>) -> mockito::ServerGuard {
        let mut server = mockito::Server::new_async().await;

        let normalize_route = |route: &str| {
            let mut route = regex::Regex::new(r"/+")
                .unwrap()
                .replace_all(format!("/{}/", route).as_str(), "/+") // match "//"
                .to_string();

            // replace tailing "/+" with "/*"
            route.replace_range(route.len() - 1.., "*");

            route
        };

        server
            .mock(
                "GET",
                mockito::Matcher::Regex(format!("^{}$", normalize_route(BASE_ROUTE))),
            )
            .with_status(http::StatusCode::OK.as_u16().into())
            .with_body(role)
            .create_async()
            .await;

        if let Some(body) = body {
            server
                .mock(
                    "GET",
                    mockito::Matcher::Regex(format!(
                        "^{}$", // whole match
                        normalize_route(format!("/{}/{}/", BASE_ROUTE, role).as_str(),)
                    )),
                )
                .with_status(http::StatusCode::OK.as_u16().into())
                .with_body(body)
                .create_async()
                .await;
        }

        server
    }

    /// A provider aimed at `server` instead of the link-local metadata address.
    fn provider_for(server: &mockito::ServerGuard) -> EcsRoleCredentialsProvider {
        let mut provider =
            EcsRoleCredentialsProvider::new_without_refresh(&EcsRoleCredentialsProviderOptions {
                ram_role: String::new(),
                ..Default::default()
            });
        provider.ram_cred_url = format!("{}{}", server.url(), BASE_ROUTE);
        provider
    }

    // The wire shape is fixed by the service, so it is checked against the
    // documented body rather than against this crate's own serializer.
    #[test]
    fn test_ecs_role_credentials_parse_the_documented_payload() {
        let credentials: EcsRoleCredentials =
            serde_json::from_str(DOCUMENTED_CREDENTIALS).expect("the documented body must parse");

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

        // The rejected-role body keeps the same keys with empty values, which
        // must read as absent rather than as a malformed timestamp.
        let rejected: EcsRoleCredentials = serde_json::from_str(REJECTED_CREDENTIALS)
            .expect("the documented failure body must parse");
        assert_eq!(rejected.expiration, None);
        assert_eq!(rejected.last_updated, None);
        assert_eq!(rejected.code.as_deref(), Some("Failure"));
    }

    #[tokio::test]
    async fn test_get_role() {
        let role_name = "role_name";
        let mock_server = mock_server(role_name, None).await;

        let response = provider_for(&mock_server)
            .http_get(&format!("{}{}", mock_server.url(), BASE_ROUTE))
            .await
            .ok()
            .unwrap();

        assert_eq!(response.status(), reqwest::StatusCode::OK);
        assert_eq!(response.text().await.unwrap(), role_name)
    }

    /// The whole path against the documented response: role name from the base
    /// route, credentials from `<base>/<role>`, handed over as `Credentials`.
    #[tokio::test]
    async fn test_get_credentials_reads_the_documented_response() {
        let role_name = "role_name";
        let mock_server = mock_server(role_name, Some(DOCUMENTED_CREDENTIALS)).await;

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
            "the documented sample expired in 2024, and the expiry check must see that"
        );
    }

    /// The service reports a rejected role through `Code`, with a 200 status.
    #[tokio::test]
    async fn test_get_credentials_reports_a_failed_code() {
        let role_name = "role_name";
        let mock_server = mock_server(role_name, Some(REJECTED_CREDENTIALS)).await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("a Failure code is an error");
        assert!(err.to_string().contains("Failure"), "{err}");
    }

    /// An unknown role is answered with 404 and a non-JSON body, which would
    /// otherwise surface as a serde error.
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
            .with_body("The specified role name does not exist.")
            .create_async()
            .await;

        let err = provider_for(&mock_server)
            .get_credentials()
            .await
            .expect_err("a 404 is an error");
        assert!(err.to_string().contains("404"), "{err}");
    }

    /// A body without the keys is rejected with the response text, which is the
    /// only clue the caller gets.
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

    #[tokio::test]
    #[ignore = "get_credentials() fetches from ECS_RAM_CRED_URL, which always fails"]
    async fn test_new_ecs_role_credentials_provider() {
        // let opts = EcsRoleCredentialsProviderOptions::default();
        // let provider = new_ecs_role_credentials_provider(&opts, None, None);
        // let credentials = provider.get_credentials().await;
    }
}
