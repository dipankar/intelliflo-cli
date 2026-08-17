//! Command handlers

pub mod clients;
pub mod leads;
pub mod advisers;
pub mod plans;
pub mod assets;
pub mod funds;
pub mod opportunities;
pub mod servicecases;
pub mod quotes;
pub mod documents;
pub mod fees;
pub mod webhooks;
pub mod tenants;
pub mod config;

use crate::cli::DataOptions;
use crate::error::CliError;
use std::io::Read;

/// Read input data from the provided options
pub fn read_input_data(opts: &DataOptions) -> Result<serde_json::Value, CliError> {
    if let Some(data) = &opts.data {
        Ok(serde_json::from_str(data)?)
    } else if let Some(file) = &opts.file {
        let content = std::fs::read_to_string(file)?;
        Ok(serde_json::from_str(&content)?)
    } else if opts.stdin {
        let mut input = String::new();
        std::io::stdin().read_to_string(&mut input)?;
        Ok(serde_json::from_str(&input)?)
    } else {
        Err(CliError::InvalidInput(
            "One of --data, --file, or --stdin must be provided".to_string(),
        ))
    }
}
