use std::any::{Any, TypeId};
use std::sync::Arc;

use async_trait::async_trait;

use super::{ExecuteContext, ExecuteMiddleware};
use crate::credential::{AnonymousCredentialsProvider, CredentialsProvider};
use crate::signer::Signer;
use crate::transport::{RequestMessage, ResponseMessage};
use crate::ClientError;

/// Fetches credentials and signs the request before delegating to the next
/// middleware.
///
/// Signing is skipped when no credentials provider is configured or when the
/// provider is the anonymous provider.
pub struct SignerExecuteMiddleware {
    next: Arc<dyn ExecuteMiddleware>,
    signer: Option<Arc<dyn Signer>>,
    credentials_provider: Option<Arc<dyn CredentialsProvider>>,
}

impl SignerExecuteMiddleware {
    pub fn new(
        next: Arc<dyn ExecuteMiddleware>,
        signer: Option<Arc<dyn Signer>>,
        credentials_provider: Option<Arc<dyn CredentialsProvider>>,
    ) -> Self {
        Self {
            next,
            signer,
            credentials_provider,
        }
    }
}

#[async_trait]
impl ExecuteMiddleware for SignerExecuteMiddleware {
    async fn execute(
        &self,
        request: &mut RequestMessage,
        context: &mut ExecuteContext,
    ) -> Result<ResponseMessage, Box<dyn std::error::Error + Send + Sync>> {
        if let Some(provider) = &self.credentials_provider {
            if provider.as_ref().type_id() != TypeId::of::<AnonymousCredentialsProvider>() {
                let credentials = provider
                    .get_credentials()
                    .await
                    .map_err(|err| ClientError {
                        code: "CredentialsFetchException".to_string(),
                        message: "fetch credentials failed".to_string(),
                        err,
                    })?;
                if !credentials.has_keys() {
                    return Err(Box::new(ClientError {
                        code: "CredentialsException".to_string(),
                        message: "credentials is empty".to_string(),
                        err: "credentials access key id or secret is empty".into(),
                    }));
                }

                context.signing_context.credentials = Some(credentials);
                self.signer
                    .as_ref()
                    .ok_or_else(|| ClientError::new("InvalidConfiguration", "Signer is not set"))?
                    .sign(&mut context.signing_context, request)?;
            }
        }

        self.next.execute(request, context).await
    }
}
