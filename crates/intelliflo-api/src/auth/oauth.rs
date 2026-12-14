//! OAuth2 Tenant Client Credentials implementation

use super::token_cache::CachedToken;
use crate::error::ApiError;
use intelliflo_config::Credentials;
use reqwest::Client;
use secrecy::{ExposeSecret, Secret};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, instrument};

/// Token response from the OAuth2 server
#[derive(Debug, Deserialize)]
#[allow(dead_code)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: u64,
    #[serde(default)]
    scope: Option<String>,
}

/// Manages OAuth2 tokens with automatic caching and refresh
pub struct TokenManager {
    credentials: Credentials,
    auth_url: String,
    http_client: Client,
    cached_token: Arc<RwLock<Option<CachedToken>>>,
}

impl TokenManager {
    /// Create a new token manager
    pub fn new(credentials: Credentials, auth_url: &str) -> Self {
        let http_client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");

        Self {
            credentials,
            auth_url: auth_url.to_string(),
            http_client,
            cached_token: Arc::new(RwLock::new(None)),
        }
    }

    /// Get a valid access token, refreshing if necessary
    #[instrument(skip(self))]
    pub async fn get_token(&self) -> Result<Secret<String>, ApiError> {
        // Check cache first
        {
            let cache = self.cached_token.read().await;
            if let Some(cached) = cache.as_ref() {
                if cached.is_valid() {
                    debug!(
                        "Using cached token (expires in {:?})",
                        cached.time_remaining()
                    );
                    return Ok(cached.access_token.clone());
                }
            }
        }

        // Refresh token
        debug!("Refreshing OAuth token");
        self.refresh_token().await
    }

    /// Refresh the access token using client credentials
    async fn refresh_token(&self) -> Result<Secret<String>, ApiError> {
        let token_url = format!("{}/connect/token", self.auth_url);

        let response = self
            .http_client
            .post(&token_url)
            .form(&[
                ("grant_type", "client_credentials"),
                ("client_id", &self.credentials.client_id),
                (
                    "client_secret",
                    self.credentials.client_secret.expose_secret(),
                ),
                ("scope", "intelliflo-office"),
            ])
            .send()
            .await
            .map_err(|e| ApiError::OAuthError(format!("Token request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(ApiError::OAuthError(format!(
                "Token request failed with status {}: {}",
                status, body
            )));
        }

        let token_response: TokenResponse = response
            .json()
            .await
            .map_err(|e| ApiError::OAuthError(format!("Failed to parse token response: {}", e)))?;

        let cached = CachedToken::new(
            token_response.access_token.clone(),
            Duration::from_secs(token_response.expires_in),
        );

        // Update cache
        *self.cached_token.write().await = Some(cached);

        debug!(
            "Token refreshed (expires in {} seconds)",
            token_response.expires_in
        );

        Ok(Secret::new(token_response.access_token))
    }

    /// Get the API key
    pub fn api_key(&self) -> &Secret<String> {
        &self.credentials.api_key
    }

    /// Get the tenant ID if set
    pub fn tenant_id(&self) -> Option<&str> {
        self.credentials.tenant_id.as_deref()
    }

    /// Invalidate the cached token (force refresh on next request)
    pub async fn invalidate(&self) {
        *self.cached_token.write().await = None;
    }
}

impl std::fmt::Debug for TokenManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenManager")
            .field("auth_url", &self.auth_url)
            .field("client_id", &self.credentials.client_id)
            .finish_non_exhaustive()
    }
}
