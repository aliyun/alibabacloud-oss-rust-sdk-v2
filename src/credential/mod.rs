use std::time::SystemTime;

mod anonymous_provider;
mod ecs_role_provider;
mod environment_provider;
mod fetcher_provider;
mod func_provider;
mod process_provider;
mod static_provider;

pub use self::anonymous_provider::*;
pub use self::ecs_role_provider::*;
pub use self::environment_provider::*;
pub use self::fetcher_provider::*;
pub use self::func_provider::*;
pub use self::process_provider::*;
pub use self::static_provider::*;

/// Represents the credentials.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct Credentials {
    // TODO remove serde macro
    #[serde(rename = "AccessKeyId")]
    pub access_key_id: String,
    #[serde(rename = "AccessKeySecret")]
    pub access_key_secret: String,
    #[serde(rename = "SecurityToken")]
    pub security_token: String,
    #[serde(rename = "Expiration")]
    pub expires: Option<SystemTime>,
}

#[allow(clippy::derivable_impls)]
impl Default for Credentials {
    fn default() -> Self {
        Credentials {
            access_key_id: String::new(),
            access_key_secret: String::new(),
            security_token: String::new(),
            expires: None,
        }
    }
}

impl Credentials {
    /// Checks if the credentials have expired.
    pub fn expired(&self) -> bool {
        match self.expires {
            Some(expire_time) => expire_time <= SystemTime::now(),
            None => false,
        }
    }

    /// Checks if both AccessKeyID and AccessKeySecret are provided.
    pub fn has_keys(&self) -> bool {
        !self.access_key_id.is_empty() && !self.access_key_secret.is_empty()
    }
}

#[cfg(test)]
mod tests_credentials {
    use std::time::Duration;

    use super::*;

    #[test]
    fn test_none_expires_credentials() {
        let credentials = Credentials {
            expires: None,
            ..Default::default()
        };
        assert!(!credentials.expired());
    }

    #[test]
    fn test_expired_credentials() {
        let credentials = Credentials {
            expires: Some(SystemTime::now() - Duration::new(3600, 0)),
            ..Default::default()
        };

        assert!(credentials.expired());
    }

    #[test]
    fn test_not_expired_credentials() {
        let credentials = Credentials {
            expires: Some(SystemTime::now() + Duration::new(3600, 0)),
            ..Default::default()
        };

        assert!(!credentials.expired());
    }

    #[test]
    fn test_has_keys_with_keys() {
        let credentials = Credentials {
            access_key_id: "access_key_id".to_string(),
            access_key_secret: "access_key_secret".to_string(),
            ..Default::default()
        };

        assert!(credentials.has_keys());
    }

    #[test]
    fn test_serde_credentials() {
        let credentials = Credentials {
            access_key_id: "access_key_id".to_string(),
            access_key_secret: "access_key_secret".to_string(),
            security_token: "security_token".to_string(),
            expires: Some(SystemTime::now() + Duration::new(3600, 0)),
        };
        let serialized_credentials = serde_json::to_string(&credentials).unwrap();
        let deserialized_credentials = serde_json::from_str(&serialized_credentials).unwrap();
        assert_eq!(credentials, deserialized_credentials);
    }
}

/// A trait for providing credentials to authenticate.
///
/// `Any` enables concrete-type identification (`type_id`) through the trait
/// object, e.g. detecting the anonymous provider to skip signing.
// `async_trait` adds `#[must_use]` to a future that is already `#[must_use]`.
#[allow(clippy::double_must_use)]
#[async_trait::async_trait]
pub trait CredentialsProvider: std::any::Any + Sync + Send {
    /// Asynchronously retrieves the credentials.
    ///
    /// # Returns
    ///
    /// - `Ok(credentials)`: If the credentials are successfully retrieved.
    /// - `Err(error)`: If an error occurs while retrieving the credentials.
    async fn get_credentials(
        &self,
    ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>>;
}

#[cfg(test)]
mod tests_credentials_provider_trait {
    use tokio;

    use super::*;

    #[tokio::test]
    async fn test_get_credentials_success() {
        // Create a mock implementation of the CredentialsProvider trait
        struct MockCredentialsProvider;
        #[async_trait::async_trait]
        impl CredentialsProvider for MockCredentialsProvider {
            async fn get_credentials(
                &self,
            ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
                // Return a dummy set of credentials
                Ok(Credentials {
                    access_key_id: "dummy_access_key_id".to_string(),
                    access_key_secret: "dummy_access_key_secret".to_string(),
                    security_token: "dummy_security_token".to_string(),
                    expires: None,
                })
            }
        }

        // Create an instance of the mock credentials provider
        let credentials_provider = MockCredentialsProvider;

        // Call the get_credentials function and assert that it returns the expected
        // credentials
        let result = credentials_provider.get_credentials().await;
        assert!(result.is_ok());
        let credentials = result.unwrap();
        assert_eq!(credentials.access_key_id, "dummy_access_key_id");
        assert_eq!(credentials.access_key_secret, "dummy_access_key_secret");
        assert_eq!(credentials.security_token, "dummy_security_token");
        assert_eq!(credentials.expires, None);
    }

    #[tokio::test]
    async fn test_get_credentials_error() {
        // Create a mock implementation of the CredentialsProvider trait
        struct MockCredentialsProvider;
        #[async_trait::async_trait]
        impl CredentialsProvider for MockCredentialsProvider {
            async fn get_credentials(
                &self,
            ) -> Result<Credentials, Box<dyn std::error::Error + Send + Sync>> {
                // Return an error indicating that credentials retrieval failed
                Err("Failed to retrieve credentials".into())
            }
        }

        // Create an instance of the mock credentials provider
        let credentials_provider = MockCredentialsProvider;

        // Call the get_credentials function and assert that it returns an error
        let result = credentials_provider.get_credentials().await;
        assert!(result.is_err());
        let error = result.unwrap_err();
        assert_eq!(error.to_string(), "Failed to retrieve credentials");
    }
}
