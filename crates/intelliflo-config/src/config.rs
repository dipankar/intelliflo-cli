//! Main configuration management

use crate::env::EnvConfig;
use crate::error::ConfigError;
use crate::profile::{Credentials, Profile, ProfileCredentials};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Default profile to use
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_profile: Option<String>,

    /// Default region (uk or us)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_region: Option<String>,

    /// Default output format (json or table)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_format: Option<String>,

    /// Named profiles
    #[serde(default)]
    pub profiles: HashMap<String, Profile>,

    /// Credentials loaded from separate file (not serialized to main config)
    #[serde(skip)]
    credentials: HashMap<String, ProfileCredentials>,

    /// Environment config (not serialized)
    #[serde(skip)]
    env_config: EnvConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            default_profile: None,
            default_region: Some("uk".to_string()),
            default_format: Some("json".to_string()),
            profiles: HashMap::new(),
            credentials: HashMap::new(),
            env_config: EnvConfig::default(),
        }
    }
}

impl Config {
    /// Get the default config directory path
    pub fn config_dir() -> Result<PathBuf, ConfigError> {
        directories::ProjectDirs::from("com", "intelliflo", "cli")
            .map(|dirs| dirs.config_dir().to_path_buf())
            .ok_or(ConfigError::NoConfigDir)
    }

    /// Get the default config file path
    pub fn config_path() -> Result<PathBuf, ConfigError> {
        Ok(Self::config_dir()?.join("config.toml"))
    }

    /// Get the credentials file path (separate for security)
    pub fn credentials_path() -> Result<PathBuf, ConfigError> {
        Ok(Self::config_dir()?.join("credentials.toml"))
    }

    /// Load configuration from default location
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(None)
    }

    /// Load configuration, optionally from a specific path
    pub fn load_from(config_path: Option<PathBuf>) -> Result<Self, ConfigError> {
        let config_path = match config_path {
            Some(p) => p,
            None => Self::config_path()?,
        };

        let mut config = if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            toml::from_str(&content)?
        } else {
            Self::default()
        };

        // Load credentials from separate file
        config.load_credentials()?;

        // Load environment config
        config.env_config = EnvConfig::load();

        Ok(config)
    }

    /// Load credentials from the credentials file
    fn load_credentials(&mut self) -> Result<(), ConfigError> {
        let creds_path = Self::credentials_path()?;

        if !creds_path.exists() {
            return Ok(());
        }

        let content = fs::read_to_string(&creds_path)?;

        #[derive(Deserialize)]
        struct CredentialsFile {
            #[serde(default)]
            profiles: HashMap<String, ProfileCredentials>,
        }

        let creds_file: CredentialsFile = toml::from_str(&content)?;
        self.credentials = creds_file.profiles;

        Ok(())
    }

    /// Save configuration to default location
    pub fn save(&self) -> Result<(), ConfigError> {
        let config_path = Self::config_path()?;

        // Ensure directory exists
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }

        let content = toml::to_string_pretty(self)?;
        write_private(&config_path, &content)?;

        Ok(())
    }

    /// Save credentials to the credentials file
    pub fn save_credentials(&self) -> Result<(), ConfigError> {
        let creds_path = Self::credentials_path()?;

        // Ensure directory exists
        if let Some(parent) = creds_path.parent() {
            fs::create_dir_all(parent)?;
        }

        #[derive(Serialize)]
        struct CredentialsFile<'a> {
            profiles: &'a HashMap<String, ProfileCredentials>,
        }

        let content = toml::to_string_pretty(&CredentialsFile {
            profiles: &self.credentials,
        })?;
        write_private(&creds_path, &content)?;

        Ok(())
    }

    /// Get a profile by name, or the default profile
    pub fn get_profile(&self, name: Option<&str>) -> Result<&Profile, ConfigError> {
        let profile_name = name
            .or(self.env_config.profile.as_deref())
            .or(self.default_profile.as_deref())
            .ok_or(ConfigError::NoProfileSpecified)?;

        self.profiles
            .get(profile_name)
            .ok_or_else(|| ConfigError::ProfileNotFound(profile_name.to_string()))
    }

    /// Get credentials for a profile
    ///
    /// Environment variables take precedence over the profile. When no
    /// profile is selected at all, credentials may come entirely from
    /// `INTELLIFLO_CLIENT_ID`, `INTELLIFLO_CLIENT_SECRET` and
    /// `INTELLIFLO_API_KEY`.
    pub fn get_credentials(&self, profile_name: Option<&str>) -> Result<Credentials, ConfigError> {
        let fallback = Profile::default();
        let profile = match self.get_profile(profile_name) {
            Ok(profile) => profile,
            Err(ConfigError::NoProfileSpecified) if self.env_config.has_credentials() => &fallback,
            Err(e) => return Err(e),
        };
        let profile_name = profile_name
            .or(self.env_config.profile.as_deref())
            .or(self.default_profile.as_deref())
            .unwrap_or("default");

        // Get credentials, preferring environment variables
        let client_id = self
            .env_config
            .client_id
            .clone()
            .or_else(|| profile.client_id.clone())
            .ok_or(ConfigError::MissingField("client_id"))?;

        let client_secret = self
            .env_config
            .client_secret
            .clone()
            .or_else(|| {
                self.credentials
                    .get(profile_name)
                    .and_then(|c| c.client_secret.clone())
            })
            .ok_or(ConfigError::MissingField("client_secret"))?;

        let api_key = self
            .env_config
            .api_key
            .clone()
            .or_else(|| {
                self.credentials
                    .get(profile_name)
                    .and_then(|c| c.api_key.clone())
            })
            .ok_or(ConfigError::MissingField("api_key"))?;

        let tenant_id = self
            .env_config
            .tenant_id
            .clone()
            .or_else(|| profile.tenant_id.clone());

        Ok(Credentials::new(
            client_id,
            client_secret,
            api_key,
            tenant_id,
        ))
    }

    /// Get the region for a profile
    pub fn get_region(&self, profile_name: Option<&str>) -> String {
        self.env_config
            .region
            .clone()
            .or_else(|| {
                self.get_profile(profile_name)
                    .ok()
                    .and_then(|p| p.region.clone())
            })
            .or_else(|| self.default_region.clone())
            .unwrap_or_else(|| "uk".to_string())
    }

    /// Get the output format
    pub fn get_format(&self) -> String {
        self.env_config
            .format
            .clone()
            .or_else(|| self.default_format.clone())
            .unwrap_or_else(|| "json".to_string())
    }

    /// Get the API base URL for a region
    pub fn get_api_url(&self, profile_name: Option<&str>) -> String {
        // Check environment first
        if let Some(url) = &self.env_config.api_url {
            return url.clone();
        }

        // Check for custom URL in profile
        if let Ok(profile) = self.get_profile(profile_name) {
            if let Some(url) = &profile.api_url {
                return url.clone();
            }
        }

        let region = self.get_region(profile_name);
        match region.as_str() {
            "us" => "https://api.us.intelliflo.net/v2".to_string(),
            _ => "https://api.gb.intelliflo.net/v2".to_string(),
        }
    }

    /// Get the auth URL for a region
    pub fn get_auth_url(&self, profile_name: Option<&str>) -> String {
        // Check environment first
        if let Some(url) = &self.env_config.auth_url {
            return url.clone();
        }

        // Check for custom URL in profile
        if let Ok(profile) = self.get_profile(profile_name) {
            if let Some(url) = &profile.auth_url {
                return url.clone();
            }
        }

        let region = self.get_region(profile_name);
        match region.as_str() {
            "us" => "https://identity.us.intelliflo.net".to_string(),
            _ => "https://identity.gb.intelliflo.net".to_string(),
        }
    }

    /// Create or update a profile
    pub fn set_profile(&mut self, name: &str, profile: Profile) {
        self.profiles.insert(name.to_string(), profile);
    }

    /// Set credentials for a profile
    pub fn set_credentials(&mut self, name: &str, credentials: ProfileCredentials) {
        self.credentials.insert(name.to_string(), credentials);
    }

    /// Delete a profile
    pub fn delete_profile(&mut self, name: &str) -> bool {
        let removed = self.profiles.remove(name).is_some();
        self.credentials.remove(name);
        removed
    }

    /// List all profile names (sorted, so output is stable)
    pub fn list_profiles(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.profiles.keys().map(|s| s.as_str()).collect();
        names.sort_unstable();
        names
    }

    /// Whether `INTELLIFLO_API_URL` / `INTELLIFLO_AUTH_URL` are set, as
    /// `(api_url_set, auth_url_set)`. These take precedence over `--region`.
    pub fn has_url_overrides(&self) -> (bool, bool) {
        (
            self.env_config.api_url.is_some(),
            self.env_config.auth_url.is_some(),
        )
    }
}

/// Write a file readable only by the owner (0600 on Unix), creating it with
/// those permissions so secrets are never briefly world-readable.
fn write_private(path: &std::path::Path, content: &str) -> std::io::Result<()> {
    use std::io::Write;

    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    // Tighten permissions on files created by older versions too.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    file.write_all(content.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env_only(client_id: &str) -> Config {
        Config {
            env_config: EnvConfig {
                client_id: Some(client_id.into()),
                client_secret: Some("s3cret".into()),
                api_key: Some("k3y".into()),
                ..EnvConfig::default()
            },
            ..Config::default()
        }
    }

    #[test]
    fn credentials_from_env_without_any_profile() {
        let config = env_only("cid");
        let creds = config.get_credentials(None).expect("env-only credentials");
        assert_eq!(creds.client_id, "cid");
        assert_eq!(config.get_api_url(None), "https://api.gb.intelliflo.net/v2");
    }

    #[test]
    fn named_missing_profile_is_still_an_error() {
        let config = env_only("cid");
        assert!(matches!(
            config.get_credentials(Some("nope")),
            Err(ConfigError::ProfileNotFound(_))
        ));
    }

    #[test]
    fn no_profile_and_no_env_is_an_error() {
        let config = Config::default();
        assert!(matches!(
            config.get_credentials(None),
            Err(ConfigError::NoProfileSpecified)
        ));
    }

    #[test]
    fn env_urls_override_region() {
        let mut config = env_only("cid");
        config.env_config.api_url = Some("http://127.0.0.1:9/v2".into());
        config.env_config.region = Some("us".into());
        assert_eq!(config.get_api_url(None), "http://127.0.0.1:9/v2");
        assert_eq!(
            config.get_auth_url(None),
            "https://identity.us.intelliflo.net"
        );
    }

    #[test]
    fn debug_output_redacts_secrets() {
        let mut config = env_only("cid");
        config.set_credentials(
            "p",
            ProfileCredentials {
                client_secret: Some("file-secret".into()),
                api_key: Some("file-key".into()),
            },
        );
        let debug = format!("{:?}", config);
        for secret in ["s3cret", "k3y", "file-secret", "file-key"] {
            assert!(!debug.contains(secret), "{secret} leaked: {debug}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn private_files_are_0600() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("intelliflo-cfg-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("credentials.toml");
        fs::write(&path, "old").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        write_private(&path, "new").unwrap();
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        fs::remove_dir_all(&dir).unwrap();
    }
}
