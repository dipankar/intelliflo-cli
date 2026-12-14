//! Data models for Intelliflo API entities
//!
//! This module contains all the data structures used by the API.

mod adviser;
mod asset;
mod client;
mod common;
mod document;
mod fee;
mod fund;
mod lead;
mod opportunity;
mod plan;
mod quote;
mod servicecase;
mod tenant;
mod webhook;

pub use adviser::*;
pub use asset::*;
pub use client::*;
pub use common::*;
pub use document::*;
pub use fee::*;
pub use fund::*;
pub use lead::*;
pub use opportunity::*;
pub use plan::*;
pub use quote::*;
pub use servicecase::*;
pub use tenant::*;
pub use webhook::*;
