//! Presigning: the accepted request types, the options, the result and the
//! `Client::presign` entry point.
//!
//! The presign engine lives in `internal::ClientImpl::presign`; this module
//! exposes it on the public `Client` facade.

use chrono::{DateTime, Utc};

use crate::models::{
    AbortMultipartUploadRequest, CompleteMultipartUploadRequest, GetObjectRequest,
    HeadObjectRequest, InitiateMultipartUploadRequest, PutObjectRequest, UploadPartRequest,
};
use crate::transform;
use crate::{Headers, OperationInput};

/// The result of presigning a request: a URL carrying the signature in query
/// parameters, valid until `expiration`.
#[derive(Debug)]
pub struct PresignResult {
    /// The presigned URL, with the signature and the other authentication
    /// parameters in its query.
    pub url: String,
    /// The HTTP method the URL must be used with; any other method fails the
    /// signature.
    pub method: http::Method,
    /// The moment the URL stops being valid, in UTC. `None` when the client
    /// signs nothing, which is the case for anonymous credentials.
    pub expiration: Option<DateTime<Utc>>,
    /// The headers covered by the signature, which must be sent unchanged
    /// along with the URL: `content-type`, `content-md5` and any `x-oss-*`
    /// header of the request, plus the configured additional headers of the
    /// V4 signature.
    pub signed_headers: Headers,
}

/// Per-request options of [`Client::presign`](crate::client::Client::presign).
///
/// Unset fields fall back to the defaults documented on each field.
#[derive(Debug, Clone, Default)]
pub struct PresignOptions {
    /// The moment the presigned URL stops being valid, defaulting to 15 minutes
    /// after the time of signing.
    ///
    /// A V4-signed URL must expire after the current time and no more than
    /// 7 days ahead; a longer or earlier moment is rejected as an invalid
    /// parameter. A V1-signed URL carries the moment itself in the query and
    /// has no upper bound.
    pub expiration: Option<DateTime<Utc>>,
}

impl PresignOptions {
    /// Sets the moment the presigned URL stops being valid.
    pub fn with_expiration(mut self, value: DateTime<Utc>) -> Self {
        self.expiration = Some(value);
        self
    }

    /// Sets how long the presigned URL stays valid, counted from now.
    ///
    /// Shorthand for `with_expiration(Utc::now() + value)`, so
    /// the caller does not have to combine an instant with a span. The V4
    /// seven-day ceiling still applies.
    ///
    /// ```
    /// use std::time::Duration;
    ///
    /// use alibabacloud_oss_sdk_rust_v2::client::PresignOptions;
    ///
    /// let options = PresignOptions::default().with_expires_in(Duration::from_secs(3600));
    /// assert!(options.expiration.is_some());
    /// ```
    pub fn with_expires_in(mut self, value: std::time::Duration) -> Self {
        self.expiration = Some(Utc::now() + value);
        self
    }
}

/// A request that [`Client::presign`](crate::client::Client::presign) turns into a URL.
///
/// The trait is sealed, so the supported set is the list of implementors below
/// and cannot be extended outside the crate.
pub trait Presignable: private::Sealed {
    /// Builds the operation input of the request, the same one the corresponding
    /// operation sends.
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>>;
}

mod private {
    pub trait Sealed {}
}

impl private::Sealed for GetObjectRequest {}

impl Presignable for GetObjectRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_get_object(self)
    }
}

impl private::Sealed for HeadObjectRequest {}

impl Presignable for HeadObjectRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_head_object(self)
    }
}

impl private::Sealed for PutObjectRequest {}

impl Presignable for PutObjectRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_put_object(self)
    }
}

impl private::Sealed for InitiateMultipartUploadRequest {}

impl Presignable for InitiateMultipartUploadRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_initiate_multipart_upload(self)
    }
}

impl private::Sealed for UploadPartRequest {}

impl Presignable for UploadPartRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_upload_part(self)
    }
}

impl private::Sealed for CompleteMultipartUploadRequest {}

impl Presignable for CompleteMultipartUploadRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_complete_multipart_upload(self)
    }
}

impl private::Sealed for AbortMultipartUploadRequest {}

impl Presignable for AbortMultipartUploadRequest {
    fn to_operation_input(
        &self,
    ) -> Result<OperationInput, Box<dyn std::error::Error + Send + Sync>> {
        transform::from_abort_multipart_upload(self)
    }
}

impl super::Client {
    /// Turns a request into a URL that carries its signature in the query, so
    /// the operation can be performed by a client that has no credentials.
    ///
    /// The request is signed without going through the executor stack: nothing
    /// is sent, so there is no retry and no transport. The returned [`PresignResult`]
    /// holds the URL, the method it must be used with, the moment it stops being
    /// valid and the headers the signature covers, which the caller of the URL
    /// must send unchanged.
    ///
    /// Anonymous credentials produce a URL that is not signed at all, whose
    /// `expiration` is `None`.
    ///
    /// # Arguments
    ///
    /// * `request` - A request of a type that implements [`Presignable`].
    /// * `opts` - Per-request options, such as the expiration moment.
    ///
    /// # Returns
    ///
    /// A `Result` containing the [`PresignResult`] if the request was signed, or
    /// a boxed `dyn std::error::Error` if the options are invalid or fetching the
    /// credentials failed.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use std::time::Duration;
    /// # use alibabacloud_oss_sdk_rust_v2::client::{Client, PresignOptions};
    /// # use alibabacloud_oss_sdk_rust_v2::config::Config;
    /// # use alibabacloud_oss_sdk_rust_v2::models::GetObjectRequest;
    /// #
    /// # tokio_test::block_on(async {
    /// let client = Client::new(&Config::default()).unwrap();
    /// let request = GetObjectRequest {
    ///     bucket: Some("my-bucket".to_string()),
    ///     key: Some("my-object".to_string()),
    ///     ..Default::default()
    /// };
    /// let opts = PresignOptions::default()
    ///     .with_expires_in(Duration::from_secs(3600));
    ///
    /// let result = client.presign(&request, opts).await.unwrap();
    /// println!("Share this URL: {}", result.url);
    /// # })
    /// ```
    pub async fn presign<R: Presignable>(
        &self,
        request: &R,
        opts: PresignOptions,
    ) -> Result<PresignResult, Box<dyn std::error::Error + Send + Sync>> {
        let input = request.to_operation_input()?;
        self.inner.presign(input, opts.expiration).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn presignable_is_sealed_for_the_supported_requests() {
        fn assert_presignable<R: Presignable>() {}
        assert_presignable::<GetObjectRequest>();
        assert_presignable::<HeadObjectRequest>();
        assert_presignable::<PutObjectRequest>();
        assert_presignable::<InitiateMultipartUploadRequest>();
        assert_presignable::<UploadPartRequest>();
        assert_presignable::<CompleteMultipartUploadRequest>();
        assert_presignable::<AbortMultipartUploadRequest>();
    }

    #[test]
    fn test_presign_options_default() {
        let opts = PresignOptions::default();
        assert!(opts.expiration.is_none());
    }

    #[test]
    fn test_presign_options_with_expiration() {
        let moment = Utc::now();
        let opts = PresignOptions::default().with_expiration(moment);
        assert_eq!(opts.expiration, Some(moment));
    }

    #[test]
    fn test_presign_options_with_expires_in() {
        let before = Utc::now();
        let opts = PresignOptions::default().with_expires_in(std::time::Duration::from_secs(3600));
        let expiration = opts.expiration.unwrap();
        assert!(expiration >= before + chrono::Duration::hours(1));
        assert!(expiration <= Utc::now() + chrono::Duration::hours(1));
    }

    #[test]
    fn test_supported_requests_build_their_operation_input() {
        presignable_is_sealed_for_the_supported_requests();

        let get = GetObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        }
        .to_operation_input()
        .unwrap();
        assert_eq!(get.method, http::Method::GET);
        assert_eq!(get.bucket.as_deref(), Some("bucket"));
        assert_eq!(get.key.as_deref(), Some("key"));

        let put = PutObjectRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        }
        .to_operation_input()
        .unwrap();
        assert_eq!(put.method, http::Method::PUT);

        let initiate = InitiateMultipartUploadRequest {
            bucket: Some("bucket".to_string()),
            key: Some("key".to_string()),
            ..Default::default()
        }
        .to_operation_input()
        .unwrap();
        assert_eq!(initiate.method, http::Method::POST);
        assert!(
            initiate
                .parameters
                .iter()
                .any(|(k, _)| k.as_str() == "uploads")
        );
    }

    #[test]
    fn test_missing_required_field_is_reported() {
        let err = GetObjectRequest {
            ..Default::default()
        }
        .to_operation_input()
        .unwrap_err();
        assert!(err.to_string().contains("bucket"));
    }
}
