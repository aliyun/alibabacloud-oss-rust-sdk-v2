use std::sync::Arc;

use super::internal::ResponseHandler;
use super::ClientOptions;
use crate::retry::NopRetryer;
use crate::{OperationInput, OP_META_KEY_RESPONSE_HANDLER};

/// Applies the operation options to the base options.
///
/// This function takes the base options and the optional options as input and
/// applies the specified options to the base options. It updates the base
/// options with the values from the optional options, if they are present.
///
/// # Arguments
///
/// * `base_options` - A mutable reference to the base options.
/// * `modified_options` - A reference to the operation-level options.
pub(super) fn apply_operation_opt(
    base_options: &mut ClientOptions,
    modified_options: &ClientOptions,
) {
    if let Some(endpoint) = &modified_options.endpoint {
        base_options.endpoint = Some(endpoint.clone());
    }

    if let Some(retry_max_attempts) = modified_options.retry_max_attempts {
        if retry_max_attempts > 0 {
            base_options.retry_max_attempts = Some(retry_max_attempts);
        }
    }

    if let Some(retryer) = &modified_options.retryer {
        base_options.retryer = Some(retryer.clone());
    }

    if base_options.retryer.is_none() {
        base_options.retryer = Some(Arc::new(NopRetryer));
    }

    if let Some(op_read_write_timeout) = modified_options.op_read_write_timeout {
        base_options.op_read_write_timeout = Some(op_read_write_timeout);
    }

    if let Some(http_client) = &modified_options.http_client {
        base_options.http_client = Some(http_client.clone());
    }

    if let Some(auth_method) = &modified_options.auth_method {
        base_options.auth_method = Some(auth_method.clone());
    }
}

/// Applies the operation metadata to the response handlers.
///
/// Response handlers registered under `OP_META_KEY_RESPONSE_HANDLER` in the
/// operation metadata are appended to the handler list.
///
/// # Arguments
///
/// * `input` - A reference to the operation input.
/// * `handlers` - A mutable reference to the response handler list.
pub(super) fn apply_operation_metadata(
    input: &OperationInput,
    handlers: &mut Vec<ResponseHandler>,
) {
    if let Some(handlers_rc) = input.op_metadata.get(OP_META_KEY_RESPONSE_HANDLER) {
        if let Some(handlers_vec) = handlers_rc.downcast_ref::<Vec<ResponseHandler>>() {
            for handler in handlers_vec {
                handlers.push(handler.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::client::Client;
    use crate::config::Config;
    use crate::credential::StaticCredentialsProvider;
    use crate::log::LogLevel;
    use crate::models::ListBucketsRequest;

    #[tokio::test]
    async fn test_service_error_403() {
        match Client::new(
            &Config::default()
                .with_region("cn-hangzhou")
                .with_credentials_provider(Arc::new(StaticCredentialsProvider::new(
                    "wrong ak",
                    "wrong sk",
                    &[],
                )))
                .with_log_level(LogLevel::Debug),
        )
        .unwrap()
        .list_buckets(&ListBucketsRequest::default())
        .await
        {
            Ok(output) => panic!("Invoke operation should not succeed: {:?}", output),
            Err(err) => {
                let service_error = err
                    .downcast_ref::<crate::ServiceError>()
                    .expect("expected ServiceError");
                assert_eq!(service_error.status_code.as_u16(), 403);
                assert!(!service_error.code.is_empty());
            }
        }
    }
}
