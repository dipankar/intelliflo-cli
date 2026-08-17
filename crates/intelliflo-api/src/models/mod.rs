//! Data models for Intelliflo API entities
//!
//! This module contains all the data structures used by the API.

mod client;
mod lead;
mod adviser;
mod plan;
mod asset;
mod fund;
mod opportunity;
mod servicecase;
mod quote;
mod document;
mod fee;
mod common;
mod webhook;
mod tenant;

pub use client::*;
pub use lead::*;
pub use adviser::*;
pub use plan::*;
pub use asset::*;
pub use fund::*;
pub use opportunity::*;
pub use servicecase::*;
pub use quote::*;
pub use document::*;
pub use fee::*;
pub use common::*;
pub use webhook::*;
pub use tenant::*;
