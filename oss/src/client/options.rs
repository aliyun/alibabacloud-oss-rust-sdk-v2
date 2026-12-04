use std::sync::Arc;
use std::time::Duration;

use url::Url;

use super::internal::ResponseHandler;
use crate::credential::CredentialsProvider;
use crate::log::Logger;
use crate::retry::Retryer;
use crate::signer::Signer;
use crate::{AuthMethod, FeatureFlags, UrlStyle};

#[allow(clippy::type_complexity)]
#[derive(Clone, Default)]
pub struct ClientOptions {
    pub product: String,
    pub region: String,
    pub endpoint: Option<Url>,
    pub retry_max_attempts: Option<u32>,
    pub retryer: Option<Arc<dyn Retryer>>,
    pub signer: Option<Arc<dyn Signer>>,
    pub credentials_provider: Option<Arc<dyn CredentialsProvider>>,
    pub http_client: Option<reqwest::Client>,
    pub response_handlers: Vec<ResponseHandler>,
    pub url_style: UrlStyle,
    pub feature_flags: FeatureFlags,
    pub op_read_write_timeout: Option<Duration>,
    pub auth_method: Option<AuthMethod>,
    pub additional_headers: Vec<String>,
}

pub fn op_read_write_timeout(value: Duration) -> impl Fn(&mut ClientOptions) {
    move |client_options: &mut ClientOptions| {
        client_options.op_read_write_timeout = Some(value);
    }
}

#[derive(Clone, Default)]
pub struct ClientInnerOptions {
    pub clock_offset: Duration,
    pub logger: Option<Arc<dyn Logger>>,
    pub user_agent: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_op_read_write_timeout() {
        let mut options = ClientOptions::default();
        let timeout = Duration::from_secs(5);
        let set_timeout = op_read_write_timeout(timeout);
        set_timeout(&mut options);
        assert_eq!(options.op_read_write_timeout.unwrap(), timeout);
    }
}
