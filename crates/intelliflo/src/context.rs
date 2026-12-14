//! Runtime context for CLI commands

use crate::error::CliError;
use intelliflo_api::auth::Region;
use intelliflo_api::{ClientOptions, IntellifloClient, RetryPolicy};
use intelliflo_config::Config;
use std::time::Duration;

/// Runtime context containing the API client
pub struct Context {
    pub client: IntellifloClient,
}

/// Global options that affect how the API client is built
#[derive(Debug, Clone, Default)]
pub struct GlobalOptions {
    pub profile: Option<String>,
    pub region: Option<String>,
    pub dry_run: bool,
    pub timeout_secs: u64,
    pub max_retries: u32,
}

/// Resolve the API and identity URLs.
///
/// `--region` picks the regional URLs, but `INTELLIFLO_API_URL` /
/// `INTELLIFLO_AUTH_URL` still win when set; otherwise the profile's custom
/// URLs or region apply.
pub fn resolve_urls(
    config: &Config,
    profile: Option<&str>,
    region: Option<&str>,
) -> (String, String) {
    let (api_env, auth_env) = config.has_url_overrides();
    let region = region.and_then(|r| r.parse::<Region>().ok());
    let api_url = match region {
        Some(r) if !api_env => r.api_url().to_string(),
        _ => config.get_api_url(profile),
    };
    let auth_url = match region {
        Some(r) if !auth_env => r.auth_url().to_string(),
        _ => config.get_auth_url(profile),
    };
    (api_url, auth_url)
}

impl Context {
    /// Create a new context with API client
    pub async fn new(opts: &GlobalOptions) -> Result<Self, CliError> {
        let config = Config::load()?;
        let profile = opts.profile.as_deref();
        let credentials = config.get_credentials(profile)?;
        let (api_url, auth_url) = resolve_urls(&config, profile, opts.region.as_deref());

        let options = ClientOptions {
            timeout: Duration::from_secs(opts.timeout_secs.max(1)),
            retry: RetryPolicy {
                max_retries: opts.max_retries,
                ..RetryPolicy::default()
            },
            dry_run: opts.dry_run,
            ..ClientOptions::default()
        };
        let client = IntellifloClient::with_options(&api_url, &auth_url, credentials, options);

        Ok(Self { client })
    }
}
