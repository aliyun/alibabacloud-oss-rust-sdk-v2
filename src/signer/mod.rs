pub mod v1;
pub mod v4;

pub use v1::*;
pub use v4::*;

use chrono::{DateTime, Duration as ChronoDuration, Utc};

use crate::Headers;
use crate::credential::Credentials;
use crate::transport::RequestMessage;

#[derive(Default, Debug)]
pub struct SigningContext {
    // input
    pub product: Option<String>,
    pub region: Option<String>,
    pub bucket: Option<String>,
    pub key: Option<String>,
    pub sub_resource: Vec<String>,
    pub additional_headers: Vec<String>,
    pub credentials: Option<Credentials>,
    pub auth_method_query: bool,
    // input and output
    pub time: Option<DateTime<Utc>>,
    /// The clock offset in seconds applied to the signing time; negative when
    /// the local clock runs ahead of the service.
    pub clock_offset: i64,
    // output
    pub signed_headers: Headers,
    pub string_to_sign: String,
    // for test
    pub sign_time: Option<DateTime<Utc>>,
}

/// The current time moved by a clock offset in seconds. An offset that cannot
/// be represented leaves the time unchanged.
pub(crate) fn now_with_offset(offset_secs: i64) -> DateTime<Utc> {
    let now = Utc::now();
    ChronoDuration::try_seconds(offset_secs)
        .and_then(|offset| now.checked_add_signed(offset))
        .unwrap_or(now)
}

/// The trait for signers.
///
/// `Any` enables concrete-type identification (`type_id`) through the trait
/// object, e.g. detecting the V4 signer for presign validation.
pub trait Signer: std::any::Any + Send + Sync {
    /// Signs the request using the provided signing context.
    fn sign(
        &self,
        ctx: &mut SigningContext,
        request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}

/// A no-op signer implementation.
pub struct NopSigner;

impl Signer for NopSigner {
    fn sign(
        &self,
        _ctx: &mut SigningContext,
        _request: &mut RequestMessage,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nop_signer() {
        let mut ctx = SigningContext::default();
        let mut request = RequestMessage::new(http::Method::GET, "https://example.com".to_string());
        let signer = NopSigner;
        let result = signer.sign(&mut ctx, &mut request);
        assert!(result.is_ok());
    }

    #[test]
    fn test_signing_context_default() {
        let ctx = SigningContext::default();
        assert_eq!(ctx.product, None);
        assert_eq!(ctx.region, None);
        assert_eq!(ctx.bucket, None);
        assert_eq!(ctx.key, None);
        assert_eq!(ctx.sub_resource, Vec::<String>::new());
        assert_eq!(ctx.additional_headers, Vec::<String>::new());
        assert_eq!(ctx.credentials, None);
        assert!(!ctx.auth_method_query);
        assert_eq!(ctx.time, None);
        assert_eq!(ctx.clock_offset, 0);
        assert_eq!(ctx.signed_headers, Headers::new());
        assert_eq!(ctx.string_to_sign, String::new());
        assert_eq!(ctx.sign_time, None);
    }

    #[test]
    fn test_now_with_offset() {
        let before = Utc::now();
        let shifted = now_with_offset(3600);
        let after = Utc::now();
        assert!(shifted >= before + ChronoDuration::hours(1));
        assert!(shifted <= after + ChronoDuration::hours(1));

        // A negative offset moves the time back.
        assert!(now_with_offset(-3600) < before);

        // An offset that cannot be represented leaves the local time.
        assert!(now_with_offset(i64::MAX) >= before);
    }
}
