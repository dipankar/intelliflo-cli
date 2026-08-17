//! Runtime context for CLI commands

use crate::error::CliError;
use crate::output::OutputFormat;
use intelliflo_api::IntellifloClient;
use intelliflo_config::Config;

/// Runtime context containing configuration and API client
#[allow(dead_code)]
pub struct Context {
    pub client: IntellifloClient,
    pub config: Config,
    pub format: OutputFormat,
}

impl Context {
    /// Create a new context with API client
    pub async fn new(
        profile: Option<&str>,
        region: Option<&str>,
        format: OutputFormat,
    ) -> Result<Self, CliError> {
        let config = Config::load()?;
        let credentials = config.get_credentials(profile)?;

        // Determine API and auth URLs
        let api_url = if let Some(region) = region {
            match region {
                "us" => "https://api.us.intelliflo.net/v2".to_string(),
                _ => "https://api.gb.intelliflo.net/v2".to_string(),
            }
        } else {
            config.get_api_url(profile)
        };

        let auth_url = if let Some(region) = region {
            match region {
                "us" => "https://identity.us.intelliflo.net".to_string(),
                _ => "https://identity.gb.intelliflo.net".to_string(),
            }
        } else {
            config.get_auth_url(profile)
        };

        let client = IntellifloClient::new(&api_url, &auth_url, credentials);

        Ok(Self {
            client,
            config,
            format,
        })
    }
}
