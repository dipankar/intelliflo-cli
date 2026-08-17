//! Configuration management for Intelliflo CLI
//!
//! This crate handles configuration file parsing, profile management,
//! and credential storage for the Intelliflo CLI.

mod config;
mod env;
mod error;
mod profile;

pub use config::Config;
pub use env::{EnvConfig, EnvVars};
pub use error::ConfigError;
pub use profile::{Credentials, Profile, ProfileCredentials};
