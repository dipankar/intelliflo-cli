//! Quote model

use super::common::*;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A product quote
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client: Option<ResourceRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime<Utc>>,
}

/// Quote result
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteResult {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote: Option<ResourceRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<ResourceRef>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub premium: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sum_assured: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term_years: Option<i32>,
}

/// Quote result benefits
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteBenefit {
    pub id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub benefit_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<Money>,
}

/// Request to create a quote
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quote_type: Option<String>,
}

/// Request to set quote status
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetQuoteStatusRequest {
    pub status: String,
}
