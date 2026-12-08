use std::env;

use crate::credential::{Credentials, CredentialsProvider};

/// Provides credentials from environment variables.
pub struct EnvironmentVariableCredentialsProvider;

impl EnvironmentVariableCredentialsProvider {
    /// Creates a new instance of `EnvironmentVariableCredentialsProvider`.
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> impl CredentialsProvider {
        EnvironmentVariableCredentialsProvider
    }
}

#[async_trait::async_trait]
impl CredentialsProvider for EnvironmentVariableCredentialsProvider {
    /// Retrieves the credentials from environment variables.
    async fn get_credentials(
        &self,
    ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
        let id = env::var("OSS_ACCESS_KEY_ID").ok();
        let secret = env::var("OSS_ACCESS_KEY_SECRET").ok();

        match (id, secret) {
            (Some(id), Some(secret)) => Ok(Credentials {
                access_key_id: id,
                access_key_secret: secret,
                security_token: env::var("OSS_SESSION_TOKEN").ok().unwrap_or_default(),
                ..Default::default()
            }),
            _ => Err(format!(
                "{} or {} is empty.",
                "OSS_ACCESS_KEY_ID", "OSS_ACCESS_KEY_SECRET"
            )
            .into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[serial_test::serial]
    async fn test_get_credentials_with_valid_env_vars() {
        // The tests above are serialized, so no other thread reads these variables while
        // they are set, which is what makes mutating the environment sound.
        unsafe {
            env::set_var("OSS_ACCESS_KEY_ID", "valid_access_key_id");
            env::set_var("OSS_ACCESS_KEY_SECRET", "valid_access_key_secret");
            env::set_var("OSS_SESSION_TOKEN", "valid_session_token");
        }

        let provider = EnvironmentVariableCredentialsProvider::new();

        let result = provider.get_credentials().await;

        assert!(result.is_ok());
        let credentials = result.unwrap();
        assert_eq!(credentials.access_key_id, "valid_access_key_id");
        assert_eq!(credentials.access_key_secret, "valid_access_key_secret");
        assert_eq!(credentials.security_token, "valid_session_token");

        unsafe {
            env::remove_var("OSS_ACCESS_KEY_ID");
            env::remove_var("OSS_ACCESS_KEY_SECRET");
            env::remove_var("OSS_SESSION_TOKEN");
        }
    }

    #[tokio::test]
    #[serial_test::serial]
    async fn test_get_credentials_with_missing_env_vars() {
        // Clear any existing environment variables
        unsafe {
            env::remove_var("OSS_ACCESS_KEY_ID");
            env::remove_var("OSS_ACCESS_KEY_SECRET");
            env::remove_var("OSS_SESSION_TOKEN");
        }

        let provider = EnvironmentVariableCredentialsProvider::new();

        let result = provider.get_credentials().await;

        assert!(result.is_err());
        assert_eq!(
            result.err().unwrap().to_string(),
            format!(
                "{} or {} is empty.",
                "OSS_ACCESS_KEY_ID", "OSS_ACCESS_KEY_SECRET"
            )
        );
    }
}
