//! OSS client: type declaration and construction.
//! Operation methods live in the private submodules (impl super::Client).

mod bucket_access_monitor;
mod bucket_acl;
mod bucket_archive_direct_read;
mod bucket_basic;
mod bucket_cors;
mod bucket_encryption;
mod bucket_https_config;
mod bucket_logging;
mod bucket_policy;
mod bucket_referer;
mod bucket_request_payment;
mod bucket_resource_group;
mod bucket_tags;
mod bucket_transfer_acceleration;
mod bucket_versioning;
mod extensions;
mod invoke_operation;
mod object_acl;
mod object_basic;
mod object_multipart;
mod object_symlink;
mod object_tagging;
mod options;
mod paginator;
mod presign;
mod public_access_block;
mod region;
mod service;

pub use self::options::*;
pub use self::paginator::Paginable;
pub use self::presign::{PresignOptions, PresignResult, Presignable};
use crate::config::Config;
use crate::internal;
use std::sync::Arc;

#[derive(Clone)]
pub struct Client {
    inner: Arc<internal::ClientImpl>,
}

impl Client {
    /// Creates a client from the configuration, returning an error if initialization fails.
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::new_with_fns(config, &[])
    }

    /// Creates a client directly from the configuration without returning an error.
    pub fn from_config(config: &Config) -> Self {
        Self::from_config_with_fns(config, &[])
    }

    pub(crate) fn from_config_with_fns(config: &Config, fns: &[ClientOptionsFn]) -> Self {
        Self {
            inner: Arc::new(internal::ClientImpl::from_config(config, fns)),
        }
    }

    /// Creates a client from the configuration plus client-option functional
    /// modifiers (`fns`), applied in order after the configuration is resolved.
    pub fn new_with_fns(
        config: &Config,
        fns: &[ClientOptionsFn],
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Self {
            inner: Arc::new(internal::ClientImpl::new(config, fns)?),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ClientError;
    use crate::credential::StaticCredentialsProvider;
    use crate::models::GetObjectRequest;
    use crate::retry::{Retryer, Standard};

    #[tokio::test]
    async fn from_config_defers_non_retryable_transport_error() {
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_proxy_host("mailto:invalid");
        let init_error = Client::new(&config).err().unwrap();
        assert!(init_error.to_string().contains("invalid proxy URL"));

        let client = Client::from_config(&config);
        let request = GetObjectRequest::default()
            .with_bucket("bucket")
            .with_key("key");
        for _ in 0..2 {
            let options = crate::OperationOptions::default().with_retry_max_attempts(5);
            let error = client
                .get_object_with_options(&request, options)
                .await
                .err()
                .unwrap();
            let client_error = error.downcast_ref::<ClientError>().unwrap();
            assert_eq!(client_error.code(), "InvalidConfiguration");
            assert_eq!(error.source().unwrap().to_string(), init_error.to_string());
            assert!(!Standard::new().is_error_retryable(error.as_ref()));
        }
    }

    #[tokio::test]
    async fn from_config_can_presign_after_transport_initialization_fails() {
        let config = Config::default()
            .with_region("cn-hangzhou")
            .with_proxy_host("mailto:invalid")
            .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
                "test-id",
                "test-secret",
                &[],
            )));
        assert!(Client::new(&config).is_err());

        let client = Client::from_config(&config);
        let request = GetObjectRequest::default()
            .with_bucket("bucket")
            .with_key("key");
        let result = client
            .presign(&request, PresignOptions::default())
            .await
            .unwrap();
        let url = url::Url::parse(&result.url).unwrap();
        assert!(
            url.query_pairs()
                .any(|(name, value)| { name == "x-oss-signature" && !value.is_empty() })
        );
    }

    #[test]
    fn client_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Client>();
        assert_send_sync::<ClientOptions>();
    }
}
