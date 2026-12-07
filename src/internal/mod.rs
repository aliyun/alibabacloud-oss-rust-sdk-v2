//! The executor stack internals.
//!
//! A request flows through a chain of middlewares:
//!
//! ```text
//! Retryer -> Signer -> ResponseChecker -> Transport
//! ```
//!
//! Each middleware wraps the next one; retrying re-signs the request and
//! re-checks the response on every attempt.

mod client_impl;
#[cfg(test)]
mod client_impl_mock_test;
mod error_handler;
mod execute_context;
mod execute_middleware;
mod execute_stack;
mod response_checker_middleware;
mod retryer_middleware;
mod signer_middleware;
mod transport_middleware;

pub(crate) use self::client_impl::*;
pub(crate) use self::error_handler::*;
pub(crate) use self::execute_context::*;
pub(crate) use self::execute_middleware::*;
pub(crate) use self::execute_stack::*;
pub(crate) use self::response_checker_middleware::*;
pub(crate) use self::retryer_middleware::*;
pub(crate) use self::signer_middleware::*;
pub(crate) use self::transport_middleware::*;
