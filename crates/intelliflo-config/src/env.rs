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
}

/// Configuration values loaded from environment variables
#[derive(Debug, Default, Clone)]
pub struct EnvConfig {
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub api_key: Option<String>,
    pub tenant_id: Option<String>,
    pub region: Option<String>,
    pub profile: Option<String>,
    pub format: Option<String>,
    pub auth_url: Option<String>,
}

impl EnvConfig {
    /// Load configuration from environment variables
    pub fn load() -> Self {
        Self {
            client_id: env::var(EnvVars::CLIENT_ID).ok(),
            client_secret: env::var(EnvVars::CLIENT_SECRET).ok(),
            api_key: env::var(EnvVars::API_KEY).ok(),
            tenant_id: env::var(EnvVars::TENANT_ID).ok(),
            region: env::var(EnvVars::REGION).ok(),
            profile: env::var(EnvVars::PROFILE).ok(),
            format: env::var(EnvVars::FORMAT).ok(),
            auth_url: env::var(EnvVars::AUTH_URL).ok(),
        }
    }

    /// Check if any credentials are set in environment
    pub fn has_credentials(&self) -> bool {
        self.client_id.is_some() || self.client_secret.is_some() || self.api_key.is_some()
    }
}
