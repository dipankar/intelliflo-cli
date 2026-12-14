//! Intelliflo API Client Library
//!
//! This crate provides a typed Rust client for the Intelliflo CRM API.
//! It handles authentication, request building, and response parsing.

pub mod auth;
pub mod client;
pub mod endpoints;
pub mod error;
pub mod models;
pub mod pagination;
pub mod retry;

pub use client::{ClientOptions, IntellifloClient};
pub use error::{exit_code, ApiError};
pub use pagination::{ListParams, PagedResponse};
pub use retry::RetryPolicy;
