//! CLI error types

use intelliflo_api::ApiError;
use intelliflo_config::ConfigError;
use thiserror::Error;

/// CLI-level errors
#[derive(Error, Debug)]
pub enum CliError {
    #[error(transparent)]
    Api(#[from] ApiError),

    #[error(transparent)]
    Config(#[from] ConfigError),

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("{0}")]
    Output(#[from] anyhow::Error),
}

impl CliError {
    /// Convert to structured JSON for output
    pub fn to_json(&self) -> serde_json::Value {
        match self {
            CliError::Api(e) => e.to_json(),
            CliError::Config(e) => serde_json::json!({
                "type": "configuration_error",
                "message": e.to_string(),
                "code": "CONFIG_ERROR"
            }),
            CliError::InvalidInput(msg) => serde_json::json!({
                "type": "input_error",
                "message": msg,
                "code": "INVALID_INPUT"
            }),
            CliError::Io(e) => serde_json::json!({
                "type": "io_error",
                "message": e.to_string(),
                "code": "IO_ERROR"
            }),
            CliError::Json(e) => serde_json::json!({
                "type": "json_error",
                "message": e.to_string(),
                "code": "JSON_ERROR"
            }),
            CliError::Output(e) => serde_json::json!({
                "type": "output_error",
                "message": e.to_string(),
                "code": "OUTPUT_ERROR"
            }),
        }
    }

    /// Get exit code for this error
    pub fn exit_code(&self) -> i32 {
        match self {
            CliError::Api(e) => e.exit_code(),
            CliError::Config(_) => 2,
            CliError::InvalidInput(_) => 3,
            CliError::Io(_) => 4,
            CliError::Json(_) => 5,
            CliError::Output(_) => 6,
        }
    }
}
