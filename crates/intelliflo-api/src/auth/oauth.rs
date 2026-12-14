//! OAuth2 Tenant Client Credentials implementation

use super::token_cache::CachedToken;
use crate::error::ApiError;
use crate::retry::{self, RetryPolicy};
use intelliflo_config::Credentials;
use reqwest::Client;
use secrecy::{ExposeSecret, Secret};
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tracing::{debug, instrument, warn};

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
    retry: RetryPolicy,
    cached_token: Arc<RwLock<Option<CachedToken>>>,
}

impl TokenManager {
    /// Create a new token manager
    ///
    /// `http_client` should carry the desired timeouts; `retry` governs
    /// retries of the token request on connection errors and 429/5xx.
    pub fn new(
        credentials: Credentials,
        auth_url: &str,
        http_client: Client,
        retry: RetryPolicy,
    ) -> Self {
        Self {
            credentials,
            auth_url: auth_url.trim_end_matches('/').to_string(),
            http_client,
            retry,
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

        let form = [
            ("grant_type", "client_credentials"),
            ("client_id", self.credentials.client_id.as_str()),
            (
                "client_secret",
                self.credentials.client_secret.expose_secret().as_str(),
            ),
            ("scope", "intelliflo-office"),
        ];

        // The token request has no side effects, so it is safe to retry.
        let mut attempt = 0u32;
        let response = loop {
            match self.http_client.post(&token_url).form(&form).send().await {
                Ok(response) => {
                    let status = response.status();
                    let transient = status.as_u16() == 429 || status.is_server_error();
                    if transient {
                        let retry_after = retry::parse_retry_after(response.headers());
                        if let Some(wait) = self.retry.delay(attempt, retry_after) {
                            warn!("Token request returned {}; retrying in {:?}", status, wait);
                            tokio::time::sleep(wait).await;
                            attempt += 1;
                            continue;
                        }
                    }
                    break response;
                }
                Err(e) => {
                    if e.is_connect() || e.is_timeout() || e.is_request() {
                        if let Some(wait) = self.retry.delay(attempt, None) {
                            warn!("Token request failed ({}); retrying in {:?}", e, wait);
                            tokio::time::sleep(wait).await;
                            attempt += 1;
                            continue;
                        }
                    }
                    return Err(ApiError::NetworkError(e));
                }
            }
        };

        let status = response.status();
        if !status.is_success() {
            let retry_after = retry::parse_retry_after(response.headers());
            let body = response.text().await.unwrap_or_default();
            let detail = token_error_detail(&body);
            return Err(match status.as_u16() {
                // invalid_client / invalid_scope etc.: the credentials are wrong.
                400 | 401 | 403 => ApiError::AuthenticationError(format!(
                    "Token request rejected ({}): {}",
                    status, detail
                )),
                429 => ApiError::RateLimited {
                    retry_after_secs: retry_after,
                },
                _ => ApiError::OAuthError(format!(
                    "Token request failed with status {}: {}",
                    status, detail
                )),
            });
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

/// Extract the OAuth2 `error` / `error_description` from a token error body
/// without echoing anything else the server sent back.
fn token_error_detail(body: &str) -> String {
    #[derive(Deserialize)]
    struct OAuthErrorBody {
        error: Option<String>,
        error_description: Option<String>,
    }
    match serde_json::from_str::<OAuthErrorBody>(body) {
        Ok(OAuthErrorBody {
            error: Some(error),
            error_description,
        }) => match error_description {
            Some(desc) => format!("{} ({})", error, desc),
            None => error,
        },
        _ => "no error details returned".to_string(),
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
