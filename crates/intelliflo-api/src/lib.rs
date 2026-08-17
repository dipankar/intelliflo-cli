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

pub use client::IntellifloClient;
pub use error::ApiError;
pub use pagination::{ListParams, PagedResponse};
