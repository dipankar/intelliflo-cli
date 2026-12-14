//! Environment variable handling for Intelliflo CLI

use std::env;

/// Environment variable names used by the CLI
pub struct EnvVars;

impl EnvVars {
    pub const CLIENT_ID: &'static str = "INTELLIFLO_CLIENT_ID";
    pub const CLIENT_SECRET: &'static str = "INTELLIFLO_CLIENT_SECRET";
    pub const API_KEY: &'static str = "INTELLIFLO_API_KEY";
    pub const TENANT_ID: &'static str = "INTELLIFLO_TENANT_ID";
    pub const REGION: &'static str = "INTELLIFLO_REGION";
    pub const PROFILE: &'static str = "INTELLIFLO_PROFILE";
    pub const FORMAT: &'static str = "INTELLIFLO_FORMAT";
    pub const AUTH_URL: &'static str = "INTELLIFLO_AUTH_URL";
    pub const API_URL: &'static str = "INTELLIFLO_API_URL";
}

/// Configuration values loaded from environment variables
#[derive(Default, Clone)]
pub struct EnvConfig {
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub api_key: Option<String>,
    pub tenant_id: Option<String>,
    pub region: Option<String>,
    pub profile: Option<String>,
    pub format: Option<String>,
    pub auth_url: Option<String>,
    pub api_url: Option<String>,
}

/// Redacts secrets so the struct can be logged safely.
impl std::fmt::Debug for EnvConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let redact = |v: &Option<String>| v.as_ref().map(|_| "<redacted>");
        f.debug_struct("EnvConfig")
            .field("client_id", &self.client_id)
            .field("client_secret", &redact(&self.client_secret))
            .field("api_key", &redact(&self.api_key))
            .field("tenant_id", &self.tenant_id)
            .field("region", &self.region)
            .field("profile", &self.profile)
            .field("format", &self.format)
            .field("auth_url", &self.auth_url)
            .field("api_url", &self.api_url)
            .finish()
    }
}

impl EnvConfig {
    /// Load configuration from environment variables
    pub fn load() -> Self {
        Self {
            client_id: non_empty(EnvVars::CLIENT_ID),
            client_secret: non_empty(EnvVars::CLIENT_SECRET),
            api_key: non_empty(EnvVars::API_KEY),
            tenant_id: non_empty(EnvVars::TENANT_ID),
            region: non_empty(EnvVars::REGION),
            profile: non_empty(EnvVars::PROFILE),
            format: non_empty(EnvVars::FORMAT),
            auth_url: non_empty(EnvVars::AUTH_URL),
            api_url: non_empty(EnvVars::API_URL),
        }
    }

    /// Check if any credentials are set in environment
    pub fn has_credentials(&self) -> bool {
        self.client_id.is_some() || self.client_secret.is_some() || self.api_key.is_some()
    }

    /// Check if all required credentials (client ID, secret, API key) are set
    pub fn has_complete_credentials(&self) -> bool {
        self.client_id.is_some() && self.client_secret.is_some() && self.api_key.is_some()
    }
}

/// Read an environment variable, treating an empty value as unset.
fn non_empty(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.trim().is_empty())
}
