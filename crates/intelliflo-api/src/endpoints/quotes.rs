//! Quotes endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing quotes
pub struct QuotesEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> QuotesEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List quotes for a client
    pub async fn list(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Quote>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/quotes", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a quote
    pub async fn get(&self, client_id: i64, quote_id: i64) -> Result<Quote, ApiError> {
        self.client
            .get(&format!("/clients/{}/quotes/{}", client_id, quote_id))
            .await
    }

    /// Check if a quote exists
    pub async fn exists(&self, client_id: i64, quote_id: i64) -> Result<bool, ApiError> {
        self.client
            .head(&format!("/clients/{}/quotes/{}", client_id, quote_id))
            .await
    }

    /// Create a quote
    pub async fn create(
        &self,
        client_id: i64,
        request: CreateQuoteRequest,
    ) -> Result<Quote, ApiError> {
        self.client
            .post(&format!("/clients/{}/quotes", client_id), &request)
            .await
    }

    /// Set quote status
    pub async fn set_status(
        &self,
        client_id: i64,
        quote_id: i64,
        status: &str,
    ) -> Result<Quote, ApiError> {
        self.client
            .post(
                &format!(
                    "/clients/{}/quotes/{}/status/{}",
                    client_id, quote_id, status
                ),
                &serde_json::json!({}),
            )
            .await
    }

    // =========================================================================
    // Quote results
    // =========================================================================

    /// List quote results
    pub async fn list_results(
        &self,
        client_id: i64,
        quote_id: i64,
    ) -> Result<PagedResponse<QuoteResult>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/quotes/{}/results",
                client_id, quote_id
            ))
            .await
    }

    /// Get a quote result
    pub async fn get_result(
        &self,
        client_id: i64,
        quote_id: i64,
        result_id: i64,
    ) -> Result<QuoteResult, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/quotes/{}/results/{}",
                client_id, quote_id, result_id
            ))
            .await
    }

    /// Check if a quote result exists
    pub async fn result_exists(
        &self,
        client_id: i64,
        quote_id: i64,
        result_id: i64,
    ) -> Result<bool, ApiError> {
        self.client
            .head(&format!(
                "/clients/{}/quotes/{}/results/{}",
                client_id, quote_id, result_id
            ))
            .await
    }

    /// Get quote result benefits
    pub async fn get_result_benefits(
        &self,
        client_id: i64,
        quote_id: i64,
        result_id: i64,
    ) -> Result<PagedResponse<QuoteBenefit>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/quotes/{}/results/{}/benefits",
                client_id, quote_id, result_id
            ))
            .await
    }
}
