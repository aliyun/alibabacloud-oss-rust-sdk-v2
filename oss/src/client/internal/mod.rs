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

mod execute_context;
mod execute_middleware;
mod execute_stack;
mod response_checker_middleware;
mod retryer_middleware;
mod signer_middleware;
mod transport_middleware;

pub use self::execute_context::*;
pub use self::execute_middleware::*;
pub use self::execute_stack::*;
pub use self::response_checker_middleware::*;
pub use self::retryer_middleware::*;
pub use self::signer_middleware::*;
pub use self::transport_middleware::*;
