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
    /// Creates a client from the configuration.
    ///
    /// The facade holds only a shared `Arc<ClientImpl>`; all resolution and
    /// executor-stack assembly live in `ClientImpl::new`.
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Self::new_with_fns(config, &[])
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

    #[test]
    fn client_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Client>();
        assert_send_sync::<ClientOptions>();
    }
}
