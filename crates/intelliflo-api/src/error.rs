//! API error types with structured JSON output for agent consumption

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// API-level errors with structured output
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    #[error("Authorization failed: {0}")]
    AuthorizationError(String),

    #[error("Resource not found: {resource_type} with id {id}")]
    NotFound { resource_type: String, id: String },

    #[error("Validation error: {0}")]
    ValidationError(ValidationErrors),

    #[error("Rate limited: retry after {retry_after_secs} seconds")]
    RateLimited { retry_after_secs: u64 },

    #[error("API error ({status}): {message}")]
    ApiError {
        status: u16,
        code: Option<String>,
        message: String,
        details: Option<serde_json::Value>,
    },

    #[error("Network error: {0}")]
    NetworkError(#[from] reqwest::Error),

    #[error("JSON parsing error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("URL parsing error: {0}")]
    UrlError(#[from] url::ParseError),

    #[error("OAuth error: {0}")]
    OAuthError(String),

    #[error("Configuration error: {0}")]
    ConfigError(#[from] intelliflo_config::ConfigError),
}

/// Collection of validation errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationErrors {
    pub errors: Vec<ValidationError>,
}

/// Single validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub code: String,
    pub message: String,
}

impl std::fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for error in &self.errors {
            writeln!(f, "  - {}: {} ({})", error.field, error.message, error.code)?;
        }
        Ok(())
    }
}

/// Response structure from Intelliflo API errors
#[derive(Debug, Deserialize)]
pub struct ApiErrorResponse {
    pub code: Option<String>,
    pub message: Option<String>,
    pub details: Option<serde_json::Value>,
    pub errors: Option<Vec<ValidationError>>,
}

impl ApiError {
    /// Create an error from an HTTP response
    pub fn from_response(status: reqwest::StatusCode, body: ApiErrorResponse) -> Self {
        match status.as_u16() {
            401 => ApiError::AuthenticationError(
                body.message
                    .unwrap_or_else(|| "Invalid credentials".to_string()),
            ),
            403 => ApiError::AuthorizationError(
                body.message
                    .unwrap_or_else(|| "Access denied".to_string()),
            ),
            404 => ApiError::NotFound {
                resource_type: "resource".to_string(),
                id: "unknown".to_string(),
            },
            422 => ApiError::ValidationError(ValidationErrors {
                errors: body.errors.unwrap_or_default(),
            }),
            429 => ApiError::RateLimited {
                retry_after_secs: 60,
            },
            _ => ApiError::ApiError {
                status: status.as_u16(),
                code: body.code,
                message: body.message.unwrap_or_else(|| "Unknown error".to_string()),
                details: body.details,
            },
        }
    }

    /// Convert to structured JSON error for CLI output
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            ApiError::AuthenticationError(msg) => serde_json::json!({
                "type": "authentication_error",
                "message": msg,
                "code": "AUTH_FAILED"
            }),
            ApiError::AuthorizationError(msg) => serde_json::json!({
                "type": "authorization_error",
                "message": msg,
                "code": "FORBIDDEN"
            }),
            ApiError::NotFound { resource_type, id } => serde_json::json!({
                "type": "not_found",
                "message": format!("{} with id {} not found", resource_type, id),
                "code": "NOT_FOUND",
                "resource_type": resource_type,
                "resource_id": id
            }),
            ApiError::ValidationError(errors) => serde_json::json!({
                "type": "validation_error",
                "message": "Validation failed",
                "code": "VALIDATION_FAILED",
                "validation_errors": errors.errors
            }),
            ApiError::RateLimited { retry_after_secs } => serde_json::json!({
                "type": "rate_limited",
                "message": format!("Rate limited. Retry after {} seconds", retry_after_secs),
                "code": "RATE_LIMITED",
                "retry_after_secs": retry_after_secs
            }),
            ApiError::ApiError {
                status,
                code,
                message,
                details,
            } => serde_json::json!({
                "type": "api_error",
                "message": message,
                "code": code,
                "status": status,
                "details": details
            }),
            ApiError::NetworkError(e) => serde_json::json!({
                "type": "network_error",
                "message": e.to_string(),
                "code": "NETWORK_ERROR"
            }),
            ApiError::JsonError(e) => serde_json::json!({
                "type": "parse_error",
                "message": e.to_string(),
                "code": "JSON_PARSE_ERROR"
            }),
            ApiError::UrlError(e) => serde_json::json!({
                "type": "url_error",
                "message": e.to_string(),
                "code": "URL_ERROR"
            }),
            ApiError::OAuthError(msg) => serde_json::json!({
                "type": "oauth_error",
                "message": msg,
                "code": "OAUTH_ERROR"
            }),
            ApiError::ConfigError(e) => serde_json::json!({
                "type": "config_error",
                "message": e.to_string(),
                "code": "CONFIG_ERROR"
            }),
        }
    }

    /// Exit code for CLI
    pub fn exit_code(&self) -> i32 {
        match self {
            ApiError::AuthenticationError(_) => 10,
            ApiError::AuthorizationError(_) => 11,
            ApiError::NotFound { .. } => 20,
            ApiError::ValidationError(_) => 30,
            ApiError::RateLimited { .. } => 40,
            ApiError::ApiError { status, .. } => match status {
                500..=599 => 50,
                _ => 51,
            },
            ApiError::NetworkError(_) => 60,
            ApiError::JsonError(_) => 70,
            ApiError::UrlError(_) => 71,
            ApiError::OAuthError(_) => 12,
            ApiError::ConfigError(_) => 2,
        }
    }
}
