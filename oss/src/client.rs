//! OSS client: type declaration and construction.
//! Operation methods live in the private submodules (impl super::Client).

mod applier;
mod bucket_acl;
mod bucket_basic;
mod error_handler;
pub mod internal;
mod invoke_operation;
mod invoker;
mod object_acl;
mod object_basic;
mod object_multipart;
mod options;
mod resolver;
mod service;
mod stream;

use self::applier::*;
pub use self::error_handler::*;
pub use self::invoker::PresignResult;
pub use self::options::*;
pub use self::resolver::*;
pub use self::stream::*;
use crate::config::Config;
use crate::log::{StandardLogPrinter, StandardLogger};
use crate::{FeatureFlags, DEFAULT_PRODUCT};
use std::sync::Arc;

#[derive(Clone)]
pub struct Client {
    pub options: ClientOptions,
    pub inner_options: ClientInnerOptions,
    pub(crate) execute_stack: Arc<internal::ExecuteStack>,
}

impl Client {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let mut options = ClientOptions {
            product: DEFAULT_PRODUCT.to_string(),
            region: config.region.clone().unwrap_or_default(),
            retry_max_attempts: config.retry_max_attempts,
            retryer: config.retryer.clone(),
            credentials_provider: config.credentials_provider.clone(),
            http_client: config.http_client.clone(),
            feature_flags: FeatureFlags::DEFAULT,
            additional_headers: config.additional_headers.clone(),
            ..Default::default()
        };

        let mut inner_options = ClientInnerOptions {
            logger: Some(Arc::new(StandardLogger::new(
                config
                    .log_printer
                    .clone()
                    .unwrap_or(Arc::new(StandardLogPrinter::default())),
                config.log_level.unwrap_or_default(),
            ))),
            user_agent: build_user_agent(config),
            ..Default::default()
        };

        resolve_endpoint(config, &mut options);
        resolve_retryer(config, &mut options);
        resolve_http_client(config, &mut options, &mut inner_options)?;
        resolve_signer(config, &mut options);
        resolve_url_style(config, &mut options);
        resolve_feature_flags(config, &mut options);

        // Assemble the executor stack: Retryer -> Signer -> ResponseChecker -> Transport.
        // The last pushed middleware is the outermost, so retries re-sign and
        // re-check the response on every attempt.
        let transport = Arc::new(internal::TransportExecuteMiddleware::new(
            options.http_client.clone().expect("HTTP client not set"),
        ));
        let mut stack = internal::ExecuteStack::new(transport);

        let retryer = options.retryer.clone().expect("Retryer not set");
        stack.push(
            Arc::new(move |next| {
                Arc::new(internal::RetryerExecuteMiddleware::new(
                    next,
                    retryer.clone(),
                ))
            }),
            "Retryer",
        );

        let signer = options.signer.clone();
        let credentials_provider = options.credentials_provider.clone();
        stack.push(
            Arc::new(move |next| {
                Arc::new(internal::SignerExecuteMiddleware::new(
                    next,
                    signer.clone(),
                    credentials_provider.clone(),
                ))
            }),
            "Signer",
        );

        stack.push(
            Arc::new(|next| Arc::new(internal::ResponseCheckerExecuteMiddleware::new(next))),
            "ResponseChecker",
        );

        Ok(Self {
            options,
            inner_options,
            execute_stack: Arc::new(stack),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn client_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Client>();
        assert_send_sync::<ClientOptions>();
        assert_send_sync::<ClientInnerOptions>();
    }
}
