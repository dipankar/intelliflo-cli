//! Token caching for OAuth2 access tokens

use secrecy::Secret;
use std::time::{Duration, Instant};

/// A cached OAuth2 access token with expiration
#[derive(Debug, Clone)]
pub struct CachedToken {
    /// The access token (sensitive)
    pub access_token: Secret<String>,
    /// When the token expires
    pub expires_at: Instant,
}

impl CachedToken {
    /// Create a new cached token
    pub fn new(access_token: String, expires_in: Duration) -> Self {
        Self {
            access_token: Secret::new(access_token),
            expires_at: Instant::now() + expires_in,
        }
    }

    /// Check if the token is still valid (with a buffer)
    pub fn is_valid(&self) -> bool {
        // Consider token invalid 60 seconds before actual expiry
        self.expires_at > Instant::now() + Duration::from_secs(60)
    }

    /// Get remaining time until expiry
    pub fn time_remaining(&self) -> Duration {
        self.expires_at
            .checked_duration_since(Instant::now())
            .unwrap_or(Duration::ZERO)
    }
}
