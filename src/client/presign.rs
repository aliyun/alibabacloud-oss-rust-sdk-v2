//! Presign result type for the public `Client` facade.
//!
//! The presign engine lives in `internal::ClientImpl::presign`; this module
//! holds the public result type returned to callers.

use std::time::SystemTime;

use url::Url;

use crate::Headers;

/// The result of presigning a request: a URL carrying the signature in query
/// parameters, valid until `expiration`.
#[derive(Debug)]
pub struct PresignResult {
    pub url: Url,
    pub method: http::Method,
    pub expiration: Option<SystemTime>,
    pub signed_headers: Headers,
}
