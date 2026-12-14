//! CLI error types and the error/exit-code contract.
//!
//! Every error is reported as `{"success": false, "error": {"code", "message",
//! "hint"?, "type", ...}}` on stderr (JSON mode) and maps to one of the exit
//! codes in [`intelliflo_api::exit_code`].

use intelliflo_api::{exit_code, ApiError};
use intelliflo_config::ConfigError;
use thiserror::Error;

/// CLI-level errors
#[derive(Error, Debug)]
pub enum CliError {
    #[error(transparent)]
    Api(#[from] ApiError),

    #[error(transparent)]
    Config(#[from] ConfigError),

    /// Invalid arguments or input data (exit code 2)
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// A named resource (e.g. a profile) does not exist (exit code 4)
    #[error("{0}")]
    NotFound(String),

    /// Command-line parsing failed (exit code 2)
    #[error("{0}")]
    Usage(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid JSON input: {0}")]
    Json(#[from] serde_json::Error),

    #[error("{0}")]
    Output(#[from] anyhow::Error),
}

impl CliError {
    /// Stable machine-readable error code
    pub fn code(&self) -> &'static str {
        match self {
            CliError::Api(e) => e.code(),
            CliError::Config(ConfigError::NoProfileSpecified)
            | CliError::Config(ConfigError::MissingField(_)) => "AUTH_NOT_CONFIGURED",
            CliError::Config(ConfigError::ProfileNotFound(_)) => "PROFILE_NOT_FOUND",
            CliError::Config(_) => "CONFIG_ERROR",
            CliError::InvalidInput(_) => "INVALID_INPUT",
            CliError::NotFound(_) => "NOT_FOUND",
            CliError::Usage(_) => "USAGE_ERROR",
            CliError::Io(_) => "IO_ERROR",
            CliError::Json(_) => "INVALID_JSON",
            CliError::Output(_) => "OUTPUT_ERROR",
        }
    }

    /// Suggested fix, if any
    pub fn hint(&self) -> Option<&'static str> {
        match self {
            CliError::Api(e) => e.hint(),
            CliError::Config(ConfigError::NoProfileSpecified)
            | CliError::Config(ConfigError::MissingField(_)) => Some(
                "Set INTELLIFLO_CLIENT_ID, INTELLIFLO_CLIENT_SECRET and INTELLIFLO_API_KEY, or create a profile with 'intelliflo config profile create' and 'intelliflo config auth login'",
            ),
            CliError::Config(ConfigError::ProfileNotFound(_)) => {
                Some("List profiles with 'intelliflo config profile list'")
            }
            CliError::Config(_) => Some("Check the files shown by 'intelliflo config show'"),
            CliError::InvalidInput(_) | CliError::Usage(_) => {
                Some("Run the command with --help for usage")
            }
            CliError::Json(_) => Some("Pass valid JSON via --data, --file or --stdin"),
            CliError::Io(_) => Some("Check the --file path and its permissions"),
            _ => None,
        }
    }

    /// Convert to the structured error object printed on stderr
    pub fn to_json(&self) -> serde_json::Value {
        if let CliError::Api(e) = self {
            return e.to_json();
        }
        let kind = match self {
            CliError::Config(_) => "configuration_error",
            CliError::InvalidInput(_) => "input_error",
            CliError::NotFound(_) => "not_found",
            CliError::Usage(_) => "usage_error",
            CliError::Io(_) => "io_error",
            CliError::Json(_) => "json_error",
            CliError::Output(_) => "output_error",
            CliError::Api(_) => unreachable!(),
        };
        let mut out = serde_json::json!({
            "code": self.code(),
            "message": self.to_string(),
            "type": kind,
        });
        if let Some(hint) = self.hint() {
            out["hint"] = hint.into();
        }
        out
    }

    /// Process exit code for this error
    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::Api(e) => e.exit_code(),
            CliError::Config(_) => exit_code::AUTH,
            CliError::InvalidInput(_) | CliError::Usage(_) => exit_code::USAGE,
            // Io and Json errors only arise from reading user-supplied input.
            CliError::Io(_) | CliError::Json(_) => exit_code::USAGE,
            CliError::NotFound(_) => exit_code::NOT_FOUND,
            CliError::Output(_) => exit_code::GENERAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_codes_follow_the_contract() {
        assert_eq!(CliError::Usage("x".into()).exit_code(), 2);
        assert_eq!(CliError::InvalidInput("x".into()).exit_code(), 2);
        assert_eq!(
            CliError::Config(ConfigError::NoProfileSpecified).exit_code(),
            3
        );
        assert_eq!(CliError::NotFound("x".into()).exit_code(), 4);
        let json_err = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
        assert_eq!(CliError::Json(json_err).exit_code(), 2);
        assert_eq!(
            CliError::Api(ApiError::RateLimited {
                retry_after_secs: None
            })
            .exit_code(),
            5
        );
    }

    #[test]
    fn error_json_has_code_message_hint() {
        let json = CliError::Config(ConfigError::MissingField("api_key")).to_json();
        assert_eq!(json["code"], "AUTH_NOT_CONFIGURED");
        assert_eq!(json["message"], "Missing required field: api_key");
        assert!(json["hint"]
            .as_str()
            .unwrap()
            .contains("INTELLIFLO_API_KEY"));
    }
}
