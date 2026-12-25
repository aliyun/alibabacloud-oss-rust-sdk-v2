//! The agentic entry points: the clients that address an agentic bucket and its
//! bucket spaces by short name.
//!
//! Operation methods live in the private submodules (impl super::AgenticBucketClient).

mod agentic_bucket;
mod agentic_bucket_acl;
mod agentic_bucket_encryption;
mod agentic_bucket_policy;
mod agentic_bucket_public_access_block;
mod agentic_bucket_quota;
mod agentic_bucket_space;
mod agentic_bucket_versioning;
mod paginator;

pub use self::paginator::Paginable;

use crate::agentic::addressing::{
    AGENTIC_BUCKET_SUFFIX, BUCKET_SPACE_SUFFIX, agentic_options_fn, with_agentic_user_agent,
};
use crate::client::Client;
use crate::config::Config;
use crate::types::{OperationInput, OperationOptions, OperationOutput};

/// Builds the client an agentic entry point runs on: the addressing that expands
/// every short bucket name, and a `User-Agent` that marks the client as agentic.
fn new_scoped_client(
    config: &Config,
    suffix: &'static str,
) -> Result<Client, Box<dyn std::error::Error + Send + Sync>> {
    let config = with_agentic_user_agent(config);
    Client::new_with_fns(&config, &[agentic_options_fn(&config, suffix)])
}

/// The client for agentic bucket configuration. A request's short bucket name is
/// expanded to `{bucket}-{account_id}-{region}-ab-apsr` from `Config::account_id` and
/// `Config::region`; both are required and must be valid. A bad setting is reported on
/// the first bucket operation, which sends nothing.
///
/// Addressing follows `Config` as it does for a plain client: virtual-hosted by
/// default, [`Config::use_path_style`] for the path form and
/// [`Config::use_virtual_hosted_alias`] for the `{bucket}-alias-ab-apsr` host
/// label. Operations the SDK does not model run through [`invoke_operation`].
///
/// [`invoke_operation`]: AgenticBucketClient::invoke_operation
pub struct AgenticBucketClient {
    client: Client,
}

impl AgenticBucketClient {
    /// Creates the client. A configuration that cannot expand a bucket name is reported
    /// on the first bucket operation.
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self {
            client: new_scoped_client(config, AGENTIC_BUCKET_SUFFIX)?,
        })
    }

    /// Creates an agentic bucket client from the configuration without returning an error.
    pub fn from_config(config: &Config) -> Self {
        let config = with_agentic_user_agent(config);
        Self {
            client: Client::from_config_with_fns(
                &config,
                &[agentic_options_fn(&config, AGENTIC_BUCKET_SUFFIX)],
            ),
        }
    }

    /// Runs an operation the SDK does not model, signed and retried like any other.
    ///
    /// The input carries the sub-resources of the operation, `agenticBucket` among them, in
    /// its `parameters`, and the short bucket name expands before the URL and the signature
    /// are built.
    ///
    /// # Arguments
    ///
    /// * `input` - The `OperationInput` containing the necessary parameters for
    ///   the operation.
    /// * `opts` - Per-operation options overriding the client-level defaults.
    ///
    /// # Returns
    ///
    /// Returns a `Result` containing the `OperationOutput` if the operation is
    /// successful, or a boxed `dyn std::error::Error` if an error occurs
    /// during the operation.
    ///
    /// # Example
    ///
    /// ```no_run
    /// # use std::collections::HashMap;
    /// # use std::sync::Arc;
    /// # use alibabacloud_oss_v2::agentic::AgenticBucketClient;
    /// # use alibabacloud_oss_v2::config::Config;
    /// # use alibabacloud_oss_v2::{OperationInput, OperationOptions};
    /// #
    /// # tokio_test::block_on(async {
    /// let config = Config::new()
    ///     .with_region("cn-hangzhou")
    ///     .with_account_id("1234567890123456");
    /// let client = AgenticBucketClient::from_config(&config);
    ///
    /// let mut parameters = HashMap::new();
    /// parameters.insert("agenticBucket".to_string(), String::new());
    ///
    /// let mut input = OperationInput {
    ///     op_name: "GetAgenticBucket".to_string(),
    ///     method: http::Method::GET,
    ///     bucket: Some("example-agentic".to_string()),
    ///     parameters,
    ///     ..Default::default()
    /// };
    /// input
    ///     .op_metadata
    ///     .set("SubResource", Arc::new(vec!["agenticBucket".to_string()]));
    ///
    /// match client.invoke_operation(&input, OperationOptions::default()).await {
    ///     Ok(output) => {
    ///         // Handle successful operation output
    ///     }
    ///     Err(err) => {
    ///         // Handle error
    ///     }
    /// }
    /// # })
    /// ```
    pub async fn invoke_operation(
        &self,
        input: &OperationInput,
        opts: OperationOptions,
    ) -> Result<OperationOutput, Box<dyn std::error::Error + Send + Sync>> {
        self.client.invoke_operation(input, opts).await
    }
}

/// Creates a client that operates on the bucket spaces of an agentic bucket. Names
/// expand to `{bucket}-{account_id}-{region}-bs-apsr`, and `Config::account_id` and
/// `Config::region` are required and must be valid.
///
/// A bucket space is a storage bucket: this returns a full [`Client`] and its object
/// operations. To keep a plain client instead, build the name with
/// [`BucketSpaceHelper`](crate::agentic::BucketSpaceHelper).
pub fn new_bucket_space_client(
    config: &Config,
) -> Result<Client, Box<dyn std::error::Error + Send + Sync>> {
    new_scoped_client(config, BUCKET_SPACE_SUFFIX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::credential::AnonymousCredentialsProvider;
    use crate::log::LogLevel;
    use crate::transport::{HttpTransport, RequestMessage, RequestOptions, ResponseMessage};
    use crate::{ClientError, OperationOptions, ResponseBody};
    use async_trait::async_trait;
    use bytes::Bytes;
    use http::{HeaderMap, Method, StatusCode};
    use std::sync::{Arc, Mutex};

    /// Answers every request with an empty `200` and records what it was sent for.
    struct Recorder {
        requests: Mutex<Vec<(String, String)>>,
    }

    impl Recorder {
        fn new() -> Arc<Self> {
            Arc::new(Self {
                requests: Mutex::new(Vec::new()),
            })
        }

        fn uris(&self) -> Vec<String> {
            self.requests
                .lock()
                .unwrap()
                .iter()
                .map(|(uri, _)| uri.clone())
                .collect()
        }

        fn user_agents(&self) -> Vec<String> {
            self.requests
                .lock()
                .unwrap()
                .iter()
                .map(|(_, agent)| agent.clone())
                .collect()
        }
    }

    #[async_trait]
    impl HttpTransport for Recorder {
        async fn send(
            &self,
            request: &mut RequestMessage,
            _options: &RequestOptions,
        ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
            let agent = request
                .headers
                .get("user-agent")
                .map_or_else(String::new, |value| {
                    value.to_str().unwrap_or_default().to_string()
                });
            self.requests
                .lock()
                .unwrap()
                .push((request.uri.clone(), agent));

            Ok(ResponseMessage {
                status: StatusCode::OK,
                headers: HeaderMap::new(),
                body: ResponseBody::Buffered(Bytes::new()),
                request_target: request.request_target(),
            })
        }
    }

    /// A configuration addressed at the recorded transport.
    fn config(recorder: &Arc<Recorder>) -> Config {
        Config::new()
            .with_region("cn-hangzhou")
            .with_account_id("1234567890123456")
            .with_credentials_provider(Arc::new(AnonymousCredentialsProvider))
            .with_http_transport(recorder.clone())
            .with_log_level(LogLevel::Off)
    }

    fn input(op_name: &str, bucket: Option<&str>, key: Option<&str>) -> OperationInput {
        OperationInput {
            op_name: op_name.to_string(),
            method: Method::GET,
            bucket: bucket.map(str::to_string),
            key: key.map(str::to_string),
            ..Default::default()
        }
    }

    async fn run(client: &Client, input: &OperationInput) {
        client
            .invoke_operation(input, OperationOptions::default())
            .await
            .expect("the recorded request succeeds");
    }

    #[tokio::test]
    async fn test_agentic_client_addresses_by_full_name() {
        let recorder = Recorder::new();
        let client = AgenticBucketClient::new(&config(&recorder)).unwrap();

        // A service-level operation addresses the endpoint as it is.
        run(&client.client, &input("ListAgenticBuckets", None, None)).await;
        run(
            &client.client,
            &input("GetAgenticBucket", Some("my-agentic"), None),
        )
        .await;
        run(
            &client.client,
            &input("PutBucketSpace", Some("my-agentic"), Some("space")),
        )
        .await;

        assert_eq!(
            recorder.uris(),
            [
                "https://oss-cn-hangzhou.aliyuncs.com/",
                "https://my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com/",
                "https://my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com/space",
            ]
        );
    }

    #[tokio::test]
    async fn test_agentic_client_invoke_operation() {
        let recorder = Recorder::new();
        let client = AgenticBucketClient::new(&config(&recorder)).unwrap();

        let output = client
            .invoke_operation(
                &input("DeleteAgenticBucket", Some("my-agentic"), None),
                OperationOptions::default(),
            )
            .await
            .unwrap();

        assert_eq!(output.status, 200);
        assert_eq!(recorder.uris().len(), 1);
    }

    #[tokio::test]
    async fn from_config_preserves_agentic_addressing_and_user_agent() {
        let recorder = Recorder::new();
        let config = config(&recorder).with_user_agent("MyApp/1.0");
        let client = AgenticBucketClient::from_config(&config);

        client
            .invoke_operation(
                &input("GetAgenticBucket", Some("my-agentic"), None),
                OperationOptions::default(),
            )
            .await
            .unwrap();

        assert_eq!(
            recorder.uris(),
            [
                "https://my-agentic-1234567890123456-cn-hangzhou-ab-apsr.oss-cn-hangzhou.aliyuncs.com/"
            ]
        );
        assert!(recorder.user_agents()[0].ends_with("/agentic-client/MyApp/1.0"));
    }

    #[tokio::test]
    async fn from_config_defers_transport_initialization_error() {
        let config = Config::new()
            .with_region("cn-hangzhou")
            .with_account_id("1234567890123456")
            .with_proxy_host("mailto:invalid");
        let init_error = AgenticBucketClient::new(&config).err().unwrap();
        assert!(init_error.to_string().contains("invalid proxy URL"));

        let client = AgenticBucketClient::from_config(&config);
        let error = client
            .invoke_operation(
                &input("GetAgenticBucket", Some("my-agentic"), None),
                OperationOptions::default(),
            )
            .await
            .unwrap_err();
        let client_error = error.downcast_ref::<ClientError>().unwrap();
        assert_eq!(client_error.code(), "InvalidConfiguration");
        assert_eq!(error.source().unwrap().to_string(), init_error.to_string());
    }

    #[tokio::test]
    async fn test_agentic_client_path_style() {
        let recorder = Recorder::new();
        let config = config(&recorder).with_use_path_style(true);
        let client = AgenticBucketClient::new(&config).unwrap();

        run(
            &client.client,
            &input("GetAgenticBucket", Some("my-agentic"), None),
        )
        .await;

        assert_eq!(
            recorder.uris(),
            [
                "https://oss-cn-hangzhou.aliyuncs.com/my-agentic-1234567890123456-cn-hangzhou-ab-apsr/"
            ]
        );
    }

    #[tokio::test]
    async fn test_agentic_client_alias_style() {
        let recorder = Recorder::new();
        let config = config(&recorder).with_use_virtual_hosted_alias(true);
        let client = AgenticBucketClient::new(&config).unwrap();

        run(
            &client.client,
            &input("GetAgenticBucket", Some("my-agentic"), Some("key")),
        )
        .await;

        assert_eq!(
            recorder.uris(),
            ["https://my-agentic-alias-ab-apsr.oss-cn-hangzhou.aliyuncs.com/key"]
        );
    }

    #[tokio::test]
    async fn test_agentic_client_reports_bad_account_id() {
        let recorder = Recorder::new();
        let mut config = config(&recorder);
        config.account_id = Some("abc".to_string());
        let client = AgenticBucketClient::new(&config).unwrap();

        let err = client
            .invoke_operation(
                &input("GetAgenticBucket", Some("my-agentic"), None),
                OperationOptions::default(),
            )
            .await
            .unwrap_err();
        let error = err.downcast_ref::<ClientError>().expect("ClientError");
        assert_eq!(error.code(), "IllegalArgument");
        assert_eq!(
            error.message(),
            "invalid account id: abc, must be pure digits"
        );
        assert!(recorder.uris().is_empty());
    }

    #[tokio::test]
    async fn test_agentic_client_reports_unset_account_id() {
        let recorder = Recorder::new();
        let mut config = config(&recorder);
        config.account_id = None;
        let client = AgenticBucketClient::new(&config).unwrap();

        let err = client
            .invoke_operation(
                &input("GetAgenticBucket", Some("my-agentic"), None),
                OperationOptions::default(),
            )
            .await
            .unwrap_err();
        let error = err.downcast_ref::<ClientError>().expect("ClientError");
        assert_eq!(error.code(), "IllegalArgument");
        assert_eq!(
            error.message(),
            "EndpointProvider returns error, detail is missing required field, Config.accountId."
        );
        assert!(recorder.uris().is_empty());

        // An operation that addresses no bucket needs neither setting.
        run(&client.client, &input("ListAgenticBuckets", None, None)).await;
        assert_eq!(recorder.uris(), ["https://oss-cn-hangzhou.aliyuncs.com/"]);
    }

    #[tokio::test]
    async fn test_agentic_client_marks_user_agent() {
        let recorder = Recorder::new();
        let config = config(&recorder).with_user_agent("MyApp/1.0");
        let client = AgenticBucketClient::new(&config).unwrap();

        run(&client.client, &input("ListAgenticBuckets", None, None)).await;

        let agents = recorder.user_agents();
        assert_eq!(agents.len(), 1);
        // The marker sits between the SDK identifier and the caller's one.
        assert!(
            agents[0].ends_with("/agentic-client/MyApp/1.0"),
            "unexpected user agent {}",
            agents[0]
        );
        assert_eq!(
            with_agentic_user_agent(&Config::new())
                .user_agent
                .as_deref(),
            Some("agentic-client")
        );
    }

    #[tokio::test]
    async fn test_bucket_space_client_addresses_by_full_name() {
        let recorder = Recorder::new();
        let client = new_bucket_space_client(&config(&recorder)).unwrap();

        run(&client, &input("GetObject", Some("space"), Some("dir/key"))).await;

        assert_eq!(
            recorder.uris(),
            [
                "https://space-1234567890123456-cn-hangzhou-bs-apsr.oss-cn-hangzhou.aliyuncs.com/dir/key"
            ]
        );
        assert!(recorder.user_agents()[0].ends_with("/agentic-client"));
    }
}
