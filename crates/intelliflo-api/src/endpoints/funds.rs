//! Funds endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing funds
pub struct FundsEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> FundsEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List funds with optional filtering and pagination
    pub async fn list(&self, params: ListParams) -> Result<PagedResponse<Fund>, ApiError> {
        self.client
            .get_with_params("/funds", &params.to_query_params())
            .await
    }

    /// Get a fund by ID
    pub async fn get(&self, id: i64) -> Result<Fund, ApiError> {
        self.client.get(&format!("/funds/{}", id)).await
    }

    /// Create a fund (non-feed funds only)
    pub async fn create(&self, request: CreateFundRequest) -> Result<Fund, ApiError> {
        self.client.post("/funds", &request).await
    }

    /// Update a fund (non-feed funds only)
    pub async fn update(&self, id: i64, request: UpdateFundRequest) -> Result<Fund, ApiError> {
        self.client.put(&format!("/funds/{}", id), &request).await
    }

    // =========================================================================
    // Fund sectors
    // =========================================================================

    /// List fund sectors
    pub async fn list_sectors(&self) -> Result<PagedResponse<FundSector>, ApiError> {
        self.client.get("/funds/sectors").await
    }

    // =========================================================================
    // Fund providers
    // =========================================================================

    /// List fund providers
    pub async fn list_providers(&self) -> Result<PagedResponse<FundProvider>, ApiError> {
        self.client.get("/funds/providers").await
    }

    // =========================================================================
    // Product providers
    // =========================================================================

    /// List product providers
    pub async fn list_product_providers(
        &self,
        params: ListParams,
    ) -> Result<PagedResponse<ProductProvider>, ApiError> {
        self.client
            .get_with_params("/productproviders", &params.to_query_params())
            .await
    }

    /// Get a product provider by ID
    pub async fn get_product_provider(&self, id: i64) -> Result<ProductProvider, ApiError> {
        self.client.get(&format!("/productproviders/{}", id)).await
    }
}
