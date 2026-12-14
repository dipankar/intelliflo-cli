//! Profile and credentials management

use secrecy::Secret;
use serde::{Deserialize, Serialize};

/// A named configuration profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    /// Display name for the profile
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,

    /// API region (uk or us)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,

    /// OAuth client ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,

    /// Tenant ID (if applicable)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tenant_id: Option<String>,

    /// Custom auth URL (optional override)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_url: Option<String>,

    /// Custom API base URL (optional override)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_url: Option<String>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: None,
            region: Some("uk".to_string()),
            client_id: None,
            tenant_id: None,
            auth_url: None,
            api_url: None,
        }
    }
}

/// Credentials for API authentication (stored separately for security)
#[derive(Clone, Serialize, Deserialize)]
pub struct ProfileCredentials {
    /// OAuth client secret
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,

    /// API key
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
}

/// Redacts secrets so the struct can be logged safely.
impl std::fmt::Debug for ProfileCredentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redact = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("ProfileCredentials")
            .field("client_secret", &redact(&self.client_secret))
            .field("api_key", &redact(&self.api_key))
            .finish()
    }
}

/// Complete credentials for API authentication
#[derive(Debug, Clone)]
pub struct Credentials {
    pub client_id: String,
    pub client_secret: Secret<String>,
    pub api_key: Secret<String>,
    pub tenant_id: Option<String>,
}

impl Credentials {
    /// Create new credentials
    pub fn new(
        client_id: String,
        client_secret: String,
        api_key: String,
        tenant_id: Option<String>,
    ) -> Self {
        Self {
            client_id,
            client_secret: Secret::new(client_secret),
            api_key: Secret::new(api_key),
            tenant_id,
        }
    }
}
