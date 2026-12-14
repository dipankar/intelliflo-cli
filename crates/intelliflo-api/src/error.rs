//! API error types with structured JSON output for agent consumption

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Process exit codes shared by the CLI. Documented in
/// `documentation/docs/reference/exit-codes.md`; keep the two in sync.
pub mod exit_code {
    /// Success.
    pub const OK: i32 = 0;
    /// General failure or an API error without a more specific code.
    pub const GENERAL: i32 = 1;
    /// Invalid command-line usage or invalid input data.
    pub const USAGE: i32 = 2;
    /// Authentication, authorisation or configuration problem.
    pub const AUTH: i32 = 3;
    /// The requested resource does not exist (HTTP 404).
    pub const NOT_FOUND: i32 = 4;
    /// Rate limited by the API (HTTP 429) after retries were exhausted.
    pub const RATE_LIMITED: i32 = 5;
    /// Network failure or timeout (including HTTP 502/503/504 after retries).
    pub const NETWORK: i32 = 6;
}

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

    #[error("Rate limited{}", retry_after_secs.map(|s| format!(": retry after {} seconds", s)).unwrap_or_default())]
    RateLimited { retry_after_secs: Option<u64> },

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

    /// Not a failure: returned instead of sending a mutating request when the
    /// client is in dry-run mode. Carries a description of the request.
    #[error("Dry run: request not sent")]
    DryRun(serde_json::Value),
}

/// Collection of validation errors
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationErrors {
    #[serde(default)]
    pub message: Option<String>,
    pub errors: Vec<ValidationError>,
}

/// Single validation error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    #[serde(default)]
    pub field: String,
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub message: String,
}

impl std::fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(message) = &self.message {
            write!(f, "{}", message)?;
        }
        for error in &self.errors {
            write!(
                f,
                "\n  - {}: {} ({})",
                error.field, error.message, error.code
            )?;
        }
        Ok(())
    }
}

/// Response structure from Intelliflo API errors
#[derive(Debug, Default, Deserialize)]
pub struct ApiErrorResponse {
    pub code: Option<String>,
    pub message: Option<String>,
    pub details: Option<serde_json::Value>,
    pub errors: Option<Vec<ValidationError>>,
}

impl ApiError {
    /// Create an error from an HTTP response status and parsed body.
    ///
    /// `path` is the request path (used to describe 404s) and `retry_after`
    /// the parsed `Retry-After` header, if any.
    pub fn from_http(
        status: reqwest::StatusCode,
        path: &str,
        body: ApiErrorResponse,
        retry_after: Option<u64>,
    ) -> Self {
        match status.as_u16() {
            401 => ApiError::AuthenticationError(
                body.message
                    .unwrap_or_else(|| "Invalid or expired credentials".to_string()),
            ),
            403 => ApiError::AuthorizationError(
                body.message.unwrap_or_else(|| "Access denied".to_string()),
            ),
            404 => {
                let path = path.split('?').next().unwrap_or(path);
                let mut segments = path.trim_matches('/').rsplit('/');
                let last = segments.next().unwrap_or_default();
                let (resource_type, id) = if last.chars().all(|c| c.is_ascii_digit()) {
                    (segments.next().unwrap_or("resource"), last)
                } else {
                    (last, "")
                };
                ApiError::NotFound {
                    resource_type: if resource_type.is_empty() {
                        "resource".to_string()
                    } else {
                        resource_type.to_string()
                    },
                    id: id.to_string(),
                }
            }
            422 => ApiError::ValidationError(ValidationErrors {
                message: body.message,
                errors: body.errors.unwrap_or_default(),
            }),
            429 => ApiError::RateLimited {
                retry_after_secs: retry_after,
            },
            _ => ApiError::ApiError {
                status: status.as_u16(),
                code: body.code,
                message: body.message.unwrap_or_else(|| {
                    status
                        .canonical_reason()
                        .unwrap_or("Unknown error")
                        .to_string()
                }),
                details: body.details,
            },
        }
    }

    /// Stable, machine-readable error code (SCREAMING_SNAKE_CASE).
    pub fn code(&self) -> &'static str {
        match self {
            ApiError::AuthenticationError(_) => "AUTH_FAILED",
            ApiError::AuthorizationError(_) => "FORBIDDEN",
            ApiError::NotFound { .. } => "NOT_FOUND",
            ApiError::ValidationError(_) => "VALIDATION_FAILED",
            ApiError::RateLimited { .. } => "RATE_LIMITED",
            ApiError::ApiError { status, .. } => match status {
                400 => "BAD_REQUEST",
                409 => "CONFLICT",
                502..=504 => "SERVICE_UNAVAILABLE",
                500..=599 => "SERVER_ERROR",
                _ => "API_ERROR",
            },
            ApiError::NetworkError(e) if e.is_timeout() => "TIMEOUT",
            ApiError::NetworkError(_) => "NETWORK_ERROR",
            ApiError::JsonError(_) => "RESPONSE_PARSE_ERROR",
            ApiError::UrlError(_) => "URL_ERROR",
            ApiError::OAuthError(_) => "OAUTH_ERROR",
            ApiError::ConfigError(_) => "CONFIG_ERROR",
            ApiError::DryRun(_) => "DRY_RUN",
        }
    }

    /// A short suggestion for how to resolve the error, if there is one.
    pub fn hint(&self) -> Option<&'static str> {
        match self {
            ApiError::AuthenticationError(_) | ApiError::OAuthError(_) => Some(
                "Check the client ID, client secret and API key ('intelliflo config auth status --check')",
            ),
            ApiError::AuthorizationError(_) => Some(
                "The app or tenant lacks permission for this resource; check scopes and the tenant ID",
            ),
            ApiError::NotFound { .. } => Some("Check the ID(s) and that they belong to this tenant"),
            ApiError::ValidationError(_) => {
                Some("Fix the fields listed in validation_errors and retry")
            }
            ApiError::RateLimited { .. } => Some("Wait for retry_after_secs, then retry"),
            ApiError::ApiError { status, .. } if *status >= 500 => {
                Some("The API is failing; retry later")
            }
            ApiError::NetworkError(_) => {
                Some("Check network connectivity, the region, or raise --timeout")
            }
            ApiError::JsonError(_) => Some(
                "The API response did not match the expected shape; re-run with --verbose to see it",
            ),
            ApiError::ConfigError(_) => {
                Some("Run 'intelliflo config show' and 'intelliflo config auth status'")
            }
            _ => None,
        }
    }

    /// Convert to structured JSON error for CLI output.
    ///
    /// Always contains `code`, `message` and `type`; `hint` when available;
    /// plus error-specific fields.
    pub fn to_json(&self) -> serde_json::Value {
        let (kind, message) = match self {
            ApiError::AuthenticationError(msg) => ("authentication_error", msg.clone()),
            ApiError::AuthorizationError(msg) => ("authorization_error", msg.clone()),
            ApiError::NotFound { resource_type, id } => (
                "not_found",
                if id.is_empty() {
                    format!("{} not found", resource_type)
                } else {
                    format!("{} with id {} not found", resource_type, id)
                },
            ),
            ApiError::ValidationError(errors) => (
                "validation_error",
                errors
                    .message
                    .clone()
                    .unwrap_or_else(|| "Validation failed".to_string()),
            ),
            ApiError::RateLimited { .. } => ("rate_limited", self.to_string()),
            ApiError::ApiError { message, .. } => ("api_error", message.clone()),
            ApiError::NetworkError(e) => ("network_error", e.to_string()),
            ApiError::JsonError(e) => ("parse_error", e.to_string()),
            ApiError::UrlError(e) => ("url_error", e.to_string()),
            ApiError::OAuthError(msg) => ("oauth_error", msg.clone()),
            ApiError::ConfigError(e) => ("configuration_error", e.to_string()),
            ApiError::DryRun(_) => ("dry_run", self.to_string()),
        };

        let mut out = serde_json::json!({
            "code": self.code(),
            "message": message,
            "type": kind,
        });
        if let Some(hint) = self.hint() {
            out["hint"] = hint.into();
        }

        match self {
            ApiError::NotFound { resource_type, id } => {
                out["resource_type"] = resource_type.clone().into();
                out["resource_id"] = id.clone().into();
                out["status"] = 404.into();
            }
            ApiError::ValidationError(errors) => {
                out["validation_errors"] = serde_json::to_value(&errors.errors).unwrap_or_default();
                out["status"] = 422.into();
            }
            ApiError::RateLimited { retry_after_secs } => {
                out["retry_after_secs"] = serde_json::json!(retry_after_secs);
                out["status"] = 429.into();
            }
            ApiError::AuthenticationError(_) => out["status"] = 401.into(),
            ApiError::AuthorizationError(_) => out["status"] = 403.into(),
            ApiError::ApiError {
                status,
                code,
                details,
                ..
            } => {
                out["status"] = (*status).into();
                if let Some(code) = code {
                    out["api_code"] = code.clone().into();
                }
                if let Some(details) = details {
                    out["details"] = details.clone();
                }
            }
            ApiError::DryRun(request) => out["request"] = request.clone(),
            _ => {}
        }
        out
    }

    /// Process exit code for this error (see [`exit_code`]).
    pub fn exit_code(&self) -> i32 {
        match self {
            ApiError::AuthenticationError(_)
            | ApiError::AuthorizationError(_)
            | ApiError::OAuthError(_)
            | ApiError::ConfigError(_) => exit_code::AUTH,
            ApiError::NotFound { .. } => exit_code::NOT_FOUND,
            ApiError::RateLimited { .. } => exit_code::RATE_LIMITED,
            ApiError::ApiError { status, .. } => match status {
                502..=504 => exit_code::NETWORK,
                _ => exit_code::GENERAL,
            },
            ApiError::NetworkError(e) if e.is_decode() || (e.is_body() && !e.is_timeout()) => {
                exit_code::GENERAL
            }
            ApiError::NetworkError(_) => exit_code::NETWORK,
            ApiError::ValidationError(_) | ApiError::JsonError(_) | ApiError::UrlError(_) => {
                exit_code::GENERAL
            }
            ApiError::DryRun(_) => exit_code::OK,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;

    fn err(status: u16, path: &str) -> ApiError {
        ApiError::from_http(
            StatusCode::from_u16(status).unwrap(),
            path,
            ApiErrorResponse::default(),
            Some(7),
        )
    }

    #[test]
    fn http_status_maps_to_exit_code() {
        assert_eq!(err(400, "/x").exit_code(), exit_code::GENERAL);
        assert_eq!(err(401, "/x").exit_code(), exit_code::AUTH);
        assert_eq!(err(403, "/x").exit_code(), exit_code::AUTH);
        assert_eq!(err(404, "/x").exit_code(), exit_code::NOT_FOUND);
        assert_eq!(err(422, "/x").exit_code(), exit_code::GENERAL);
        assert_eq!(err(429, "/x").exit_code(), exit_code::RATE_LIMITED);
        assert_eq!(err(500, "/x").exit_code(), exit_code::GENERAL);
        assert_eq!(err(502, "/x").exit_code(), exit_code::NETWORK);
        assert_eq!(err(503, "/x").exit_code(), exit_code::NETWORK);
        assert_eq!(err(504, "/x").exit_code(), exit_code::NETWORK);
    }

    #[test]
    fn not_found_describes_resource_from_path() {
        let json = err(404, "/clients/123/plans/456").to_json();
        assert_eq!(json["code"], "NOT_FOUND");
        assert_eq!(json["resource_type"], "plans");
        assert_eq!(json["resource_id"], "456");
        assert_eq!(json["message"], "plans with id 456 not found");

        let json = err(404, "/clients/client_segments?x=1").to_json();
        assert_eq!(json["message"], "client_segments not found");
    }

    #[test]
    fn rate_limit_carries_retry_after() {
        let json = err(429, "/clients").to_json();
        assert_eq!(json["code"], "RATE_LIMITED");
        assert_eq!(json["retry_after_secs"], 7);
        assert!(json["hint"].is_string());
    }

    #[test]
    fn api_error_json_has_stable_code_and_api_code() {
        let e = ApiError::from_http(
            StatusCode::BAD_REQUEST,
            "/clients",
            ApiErrorResponse {
                code: Some("InvalidFilter".into()),
                message: Some("bad filter".into()),
                ..Default::default()
            },
            None,
        );
        let json = e.to_json();
        assert_eq!(json["code"], "BAD_REQUEST");
        assert_eq!(json["api_code"], "InvalidFilter");
        assert_eq!(json["message"], "bad filter");
        assert_eq!(json["status"], 400);
    }
}
