//! Config command handler

use crate::cli::{AuthAction, ConfigAction, ConfigCommand, ProfileAction};
use crate::context::{resolve_urls, Context, GlobalOptions};
use crate::error::CliError;
use crate::output::{Output, OutputExt};
use intelliflo_config::{Config, EnvConfig, Profile, ProfileCredentials};

pub async fn execute(
    cmd: ConfigCommand,
    globals: &GlobalOptions,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        ConfigAction::Show => {
            let config = Config::load()?;
            output.print_data(&serde_json::json!({
                "default_profile": config.default_profile,
                "default_region": config.default_region,
                "default_format": config.default_format,
                "profiles": config.list_profiles(),
                "config_path": Config::config_path().ok(),
                "credentials_path": Config::credentials_path().ok(),
            }))?;
        }
        ConfigAction::Set { key, value } => {
            let mut config = Config::load()?;
            match key.as_str() {
                "default_profile" => config.default_profile = Some(value.clone()),
                "default_region" => config.default_region = Some(value.clone()),
                "default_format" => config.default_format = Some(value.clone()),
                _ => {
                    return Err(CliError::InvalidInput(format!(
                        "Unknown config key: {}. Valid keys: default_profile, default_region, default_format",
                        key
                    )));
                }
            }
            config.save()?;
            output.print_success(&format!("Set {} = {}", key, value));
        }
        ConfigAction::Profile(cmd) => {
            handle_profile(cmd.action, output).await?;
        }
        ConfigAction::Auth(cmd) => {
            handle_auth(cmd.action, globals, output).await?;
        }
    }
    Ok(())
}

async fn handle_profile(action: ProfileAction, output: &dyn Output) -> Result<(), CliError> {
    match action {
        ProfileAction::List => {
            let config = Config::load()?;
            let profiles: Vec<_> = config
                .list_profiles()
                .into_iter()
                .map(|name| {
                    let is_default = config.default_profile.as_deref() == Some(name);
                    serde_json::json!({
                        "name": name,
                        "is_default": is_default
                    })
                })
                .collect();
            output.print_data(&serde_json::json!({ "profiles": profiles }))?;
        }
        ProfileAction::Create {
            name,
            client_id,
            region,
            tenant_id,
        } => {
            let mut config = Config::load()?;
            let profile = Profile {
                name: Some(name.clone()),
                region: Some(region),
                client_id: Some(client_id),
                tenant_id,
                auth_url: None,
                api_url: None,
            };
            config.set_profile(&name, profile);
            config.save()?;
            output.print_success(&format!("Profile '{}' created successfully", name));
        }
        ProfileAction::Delete { name } => {
            let mut config = Config::load()?;
            if config.delete_profile(&name) {
                config.save()?;
                config.save_credentials()?;
                output.print_success(&format!("Profile '{}' deleted successfully", name));
            } else {
                return Err(CliError::NotFound(format!("Profile '{}' not found", name)));
            }
        }
        ProfileAction::Use { name } => {
            let mut config = Config::load()?;
            if !config.list_profiles().contains(&name.as_str()) {
                return Err(CliError::NotFound(format!("Profile '{}' not found", name)));
            }
            config.default_profile = Some(name.clone());
            config.save()?;
            output.print_success(&format!("Default profile set to '{}'", name));
        }
    }
    Ok(())
}

async fn handle_auth(
    action: AuthAction,
    globals: &GlobalOptions,
    output: &dyn Output,
) -> Result<(), CliError> {
    match action {
        AuthAction::Login {
            profile,
            client_secret,
            api_key,
        } => {
            let mut config = Config::load()?;
            let profile_name = profile.or(config.default_profile.clone()).ok_or_else(|| {
                CliError::InvalidInput(
                    "No profile specified and no default profile set".to_string(),
                )
            })?;

            let credentials = ProfileCredentials {
                client_secret: Some(client_secret),
                api_key: Some(api_key),
            };
            config.set_credentials(&profile_name, credentials);
            config.save_credentials()?;
            output.print_success(&format!("Credentials saved for profile '{}'", profile_name));
        }
        AuthAction::Logout { profile } => {
            let mut config = Config::load()?;
            let profile_name = profile.or(config.default_profile.clone()).ok_or_else(|| {
                CliError::InvalidInput(
                    "No profile specified and no default profile set".to_string(),
                )
            })?;

            let empty_creds = ProfileCredentials {
                client_secret: None,
                api_key: None,
            };
            config.set_credentials(&profile_name, empty_creds);
            config.save_credentials()?;
            output.print_success(&format!(
                "Credentials cleared for profile '{}'",
                profile_name
            ));
        }
        AuthAction::Status { profile, check } => {
            let config = Config::load()?;
            let env = EnvConfig::load();
            let profile_name = profile
                .or(env.profile.clone())
                .or(config.default_profile.clone());
            let source = if env.has_complete_credentials() {
                "environment"
            } else if env.has_credentials() {
                "environment+profile"
            } else {
                "profile"
            };

            match config.get_credentials(profile_name.as_deref()) {
                Ok(credentials) => {
                    let (api_url, auth_url) =
                        resolve_urls(&config, profile_name.as_deref(), globals.region.as_deref());
                    let mut status = serde_json::json!({
                        "profile": profile_name,
                        "configured": true,
                        "authenticated": true,
                        "credential_source": source,
                        "client_id": credentials.client_id,
                        "tenant_id": credentials.tenant_id,
                        "region": config.get_region(profile_name.as_deref()),
                        "api_url": api_url,
                        "auth_url": auth_url,
                    });
                    if check {
                        // Request a token so the credentials are actually verified.
                        let ctx = Context::new(&GlobalOptions {
                            profile: profile_name.clone(),
                            dry_run: false,
                            ..globals.clone()
                        })
                        .await?;
                        ctx.client.check_auth().await?;
                        status["token_check"] = "ok".into();
                    } else {
                        status["token_check"] = "skipped".into();
                    }
                    output.print_data(&status)?;
                }
                Err(e) => {
                    let err = CliError::from(e);
                    if check {
                        return Err(err);
                    }
                    // Without --check this is a status report, not a failure.
                    output.print_data(&serde_json::json!({
                        "profile": profile_name,
                        "configured": false,
                        "authenticated": false,
                        "error": err.to_json(),
                    }))?;
                }
            }
        }
    }
    Ok(())
}
