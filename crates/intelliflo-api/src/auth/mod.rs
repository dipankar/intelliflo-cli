//! Authentication module for Intelliflo API
//!
//! Implements OAuth2 Tenant Client Credentials flow.

mod oauth;
mod token_cache;

pub use oauth::TokenManager;
pub use token_cache::CachedToken;

/// Region configuration for API endpoints
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Uk,
    Us,
}

impl Region {
    /// Get the API base URL for this region
    pub fn api_url(&self) -> &'static str {
        match self {
            Region::Uk => "https://api.gb.intelliflo.net/v2",
            Region::Us => "https://api.us.intelliflo.net/v2",
        }
    }

    /// Get the identity server URL for this region
    pub fn auth_url(&self) -> &'static str {
        match self {
            Region::Uk => "https://identity.gb.intelliflo.net",
            Region::Us => "https://identity.us.intelliflo.net",
        }
    }
}

impl std::str::FromStr for Region {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "uk" | "gb" => Ok(Region::Uk),
            "us" => Ok(Region::Us),
            _ => Err(format!("Unknown region: {}. Use 'uk' or 'us'", s)),
        }
    }
}

impl std::fmt::Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Region::Uk => write!(f, "uk"),
            Region::Us => write!(f, "us"),
        }
    }
}
