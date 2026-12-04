use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use chrono::{DateTime, Utc};
use url::Url;

use super::internal::{ExecuteContext, ResponseHandler};
use super::{
    apply_operation_metadata, apply_operation_opt, try_convert_service_error, Client, ClientOptions,
};
use crate::credential::AnonymousCredentialsProvider;
use crate::retry::DEFAULT_MAX_ATTEMPTS;
use crate::signer::{SigningContext, SIGN_TIME, SUB_RESOURCE};
use crate::transport::RequestMessage;
use crate::utils::{build_url, is_valid_endpoint};
use crate::{
    AuthMethod, ClientError, OperationInput, OperationMetadata, OperationOutput,
    HEADER_OSS_DATE, HTTP_HEADER_USER_AGENT,
};

/// The result of presigning a request: a URL carrying the signature in query
/// parameters, valid until `expiration`.
pub struct PresignResult {
    pub url: Url,
    pub method: http::Method,
    pub expiration: Option<SystemTime>,
    pub signed_headers: HashMap<String, String>,
}

impl Client {
    /// Invokes an operation on the Alibaba Cloud OSS service.
    ///
    /// Builds the request message and execute context from the operation
    /// input, then runs them through the executor stack
    /// (Retryer -> Signer -> ResponseChecker -> Transport).
    ///
    /// # Arguments
    ///
    /// * `input` - The [OperationInput] object containing the input parameters
    ///   for the operation.
    /// * `option_modifiers` - A vector of functions that modify the
    ///   [ClientOptions] for the operation.
    #[allow(clippy::type_complexity)]
    pub(crate) async fn invoke_operation_inner(
        &self,
        input: OperationInput,
        option_modifiers: Vec<fn(&mut ClientOptions)>,
    ) -> Result<OperationOutput, Box<dyn std::error::Error + Send + Sync>> {
        let logger = self.inner_options.logger.as_ref().expect("Logger not set");

        let input_op_name = input.op_name.clone();
        let input_bucket = input.bucket.clone();
        let input_key = input.key.clone();

        logger.info(
            format!(
                "InvokeOperation Start\nOpName: {}\nBucket: {:#?}\nKey: {:#?}",
                input_op_name, input_bucket, input_key
            )
            .as_str(),
        );

        let mut options = self.options.clone();
        let mut modified_options = ClientOptions::default();
        for option_modifier in option_modifiers {
            option_modifier(&mut modified_options);
        }
        apply_operation_opt(&mut options, &modified_options);

        let input_clone = input.clone();
        let (mut request, mut context) =
            self.build_request_context(input, &options, &modified_options)?;

        let result = self.execute_stack.execute(&mut request, &mut context).await;

        logger.info(
            format!(
                "InvokeOperation End\nOpName: {}\nBucket: {:#?}\nKey: {:#?}\nResult: {:#?}",
                input_op_name,
                input_bucket,
                input_key,
                result.as_ref().map(|_| "Ok").map_err(|e| e.to_string())
            )
            .as_str(),
        );

        let mut response = result?;
        let body = response.into_body_stream();
        Ok(OperationOutput {
            input: Some(input_clone),
            status: response.status,
            headers: response.headers,
            body,
            op_metadata: OperationMetadata::default(),
        })
    }

    /// Presigns the operation input, returning a URL with the signature in
    /// query parameters. The request is signed directly without going through
    /// the executor stack (no retry, no transport).
    #[allow(dead_code)]
    pub(crate) async fn presign_inner(
        &self,
        input: OperationInput,
        expiration: Option<SystemTime>,
    ) -> Result<PresignResult, Box<dyn std::error::Error + Send + Sync>> {
        let mut options = self.options.clone();
        options.auth_method = Some(AuthMethod::Query);
        let modified_options = ClientOptions::default();

        let (mut request, mut context) =
            self.build_request_context(input, &options, &modified_options)?;

        let now = SystemTime::now() + self.inner_options.clock_offset;
        let expiration = expiration.unwrap_or(now + Duration::from_secs(15 * 60));

        // V4 presigned URLs are valid for at most 7 days.
        if Self::is_v4_signer(&options) {
            let duration = expiration
                .duration_since(now)
                .map_err(|_| {
                    ClientError::new(
                        "InvalidParameter",
                        "expiration is before the current time",
                    )
                })?;
            if duration > Duration::from_secs(7 * 24 * 3600) {
                return Err(Box::new(ClientError::new(
                    "InvalidParameter",
                    "expiration exceeds the maximum of 7 days for V4 signature",
                )));
            }
        }

        context.signing_context.sign_time = Some(now);
        context.signing_context.time = Some(expiration);

        if let Some(provider) = &options.credentials_provider {
            if provider.as_ref().type_id() != TypeId::of::<AnonymousCredentialsProvider>() {
                let credentials = provider.get_credentials().await?;
                if !credentials.has_keys() {
                    return Err(Box::new(ClientError::new(
                    "CredentialsException",
                    "credentials is empty",
                )));
                }
                context.signing_context.credentials = Some(credentials);
            }
        }

        options
            .signer
            .as_ref()
            .ok_or_else(|| ClientError::new("InvalidConfiguration", "Signer is not set"))?
            .sign(&mut context.signing_context, &mut request)?;

        Ok(PresignResult {
            url: request.uri,
            method: request.method,
            expiration: Some(expiration),
            signed_headers: request.headers,
        })
    }

    /// Validates options/input and builds the request message and execute
    /// context for one operation.
    fn build_request_context(
        &self,
        mut input: OperationInput,
        options: &ClientOptions,
        modified_options: &ClientOptions,
    ) -> Result<(RequestMessage, ExecuteContext), Box<dyn std::error::Error + Send + Sync>> {
        // Validate client options and input parameters to catch client errors early.
        if let Some(max_attempts) = options.retry_max_attempts {
            if max_attempts == 0 {
                return Err(Box::new(ClientError {
                    code: "InvalidParameter".to_string(),
                    message: "retry_max_attempts must be greater than zero".to_string(),
                    err: "retry_max_attempts must be greater than zero".into(),
                }));
            }
        }

        if let Some(bucket) = &input.bucket {
            if bucket.is_empty() {
                return Err(Box::new(ClientError {
                    code: "InvalidParameter".to_string(),
                    message: "bucket parameter cannot be empty".to_string(),
                    err: "bucket parameter cannot be empty".into(),
                }));
            }
        }

        if let Some(key) = &input.key {
            if key.is_empty() {
                return Err(Box::new(ClientError {
                    code: "InvalidParameter".to_string(),
                    message: "key parameter cannot be empty".to_string(),
                    err: "key parameter cannot be empty".into(),
                }));
            }
        }

        let endpoint = options.endpoint.as_ref().ok_or_else(|| ClientError {
            code: "InvalidConfiguration".to_string(),
            message: "endpoint is not set".to_string(),
            err: "endpoint is not set".into(),
        })?;
        if !is_valid_endpoint(endpoint.as_str()) {
            return Err(Box::new(ClientError {
                code: "InvalidConfiguration".to_string(),
                message: format!("endpoint {} is invalid", endpoint),
                err: format!("endpoint {} is invalid", endpoint).into(),
            }));
        }

        // Region is required for the V4 signature.
        if Self::is_v4_signer(options) && options.region.is_empty() {
            return Err(Box::new(ClientError {
                code: "InvalidConfiguration".to_string(),
                message: "region is not set (required for V4 signature)".to_string(),
                err: "region is not set (required for V4 signature)".into(),
            }));
        }

        // URL
        let (host, path) = build_url(&input, options);
        let mut url = format!("{}://{}{}", endpoint.scheme(), host, path);
        if !input.parameters.is_empty() {
            url = format!(
                "{}?{}",
                url,
                input
                    .parameters
                    .iter()
                    .map(|(k, v)| if !v.is_empty() {
                        format!("{}={}", k, v)
                    } else {
                        k.to_string()
                    })
                    .collect::<Vec<String>>()
                    .join("&")
            );
        }
        let uri = Url::parse(&url)?;

        let mut request = RequestMessage::new(input.method.clone(), uri);
        for (k, v) in &input.headers {
            request.insert_header(k, v.clone());
        }
        request.insert_header(
            HTTP_HEADER_USER_AGENT,
            self.inner_options.user_agent.clone(),
        );

        // Signing time: from the x-oss-date header or the SIGN_TIME metadata.
        let sign_time = if let Some(date_str) = request.header(HEADER_OSS_DATE) {
            let datetime: DateTime<Utc> = DateTime::parse_from_rfc2822(date_str)
                .map(|dt| dt.into())
                .or_else(|_| date_str.parse::<DateTime<Utc>>())
                .map_err(|_| ClientError {
                    code: "InvalidParameter".to_string(),
                    message: format!("invalid {} header: {}", HEADER_OSS_DATE, date_str),
                    err: format!("invalid date string: {}", date_str).into(),
                })?;
            Some(datetime.into())
        } else if let Some(sign_time) = input.op_metadata.get(SIGN_TIME) {
            Some(
                *sign_time
                    .downcast_ref::<SystemTime>()
                    .ok_or_else(|| {
                        ClientError::new(
                            "InvalidParameter",
                            "Invalid sign time in operation metadata",
                        )
                    })?,
            )
        } else {
            None
        };

        let sub_resource: Vec<String> = input
            .op_metadata
            .get(SUB_RESOURCE)
            .and_then(|value| value.downcast_ref::<Vec<String>>())
            .cloned()
            .unwrap_or_default();

        let signing_context = SigningContext {
            product: Some(options.product.clone()),
            region: Some(options.region.clone()),
            bucket: input.bucket.clone(),
            key: input.key.clone(),
            sub_resource,
            auth_method_query: options
                .auth_method
                .as_ref()
                .map_or(false, |auth_method| auth_method.eq(&AuthMethod::Query)),
            clock_offset: self.inner_options.clock_offset,
            additional_headers: options.additional_headers.clone(),
            time: sign_time,
            ..Default::default()
        };

        // Body: moved into the request message; streams are not replayable.
        request.body = input.body.take();
        let request_body_replayable = request.is_body_replayable();

        // Response handlers: service-error handler first, then client-level,
        // operation-level and metadata handlers.
        let mut on_response_message: Vec<ResponseHandler> =
            vec![Arc::new(|response| try_convert_service_error(response))];
        on_response_message.extend(options.response_handlers.iter().cloned());
        on_response_message.extend(modified_options.response_handlers.iter().cloned());
        apply_operation_metadata(&input, &mut on_response_message);

        let context = ExecuteContext {
            retry_max_attempts: self.retry_max_attempts(options),
            request_once_timeout: options.op_read_write_timeout,
            signing_context,
            on_response_message,
            feature_flags: options.feature_flags.clone(),
            request_body_replayable,
        };

        Ok((request, context))
    }

    /// Determines whether the configured signer is the V4 signer.
    fn is_v4_signer(options: &ClientOptions) -> bool {
        options.signer.as_ref().map_or(false, |signer| {
            signer.as_ref().type_id() == TypeId::of::<crate::signer::SignerV4>()
        })
    }

    /// Determines the maximum number of retry attempts for a request.
    fn retry_max_attempts(&self, options: &ClientOptions) -> u32 {
        if let Some(retry_max_attempts) = options.retry_max_attempts {
            if retry_max_attempts == 0 {
                return DEFAULT_MAX_ATTEMPTS;
            }
            retry_max_attempts
        } else if let Some(retryer) = &options.retryer {
            retryer.max_attempts()
        } else {
            DEFAULT_MAX_ATTEMPTS
        }
    }
}
