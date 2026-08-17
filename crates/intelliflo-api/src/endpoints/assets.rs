//! Assets endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing client assets
pub struct AssetsEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> AssetsEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List assets for a client
    pub async fn list(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Asset>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/assets", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get an asset by ID
    pub async fn get(&self, client_id: i64, asset_id: i64) -> Result<Asset, ApiError> {
        self.client
            .get(&format!("/clients/{}/assets/{}", client_id, asset_id))
            .await
    }

    /// Create an asset for a client
    pub async fn create(
        &self,
        client_id: i64,
        request: CreateAssetRequest,
    ) -> Result<Asset, ApiError> {
        self.client
            .post(&format!("/clients/{}/assets", client_id), &request)
            .await
    }

    /// Update an asset
    pub async fn update(
        &self,
        client_id: i64,
        asset_id: i64,
        request: UpdateAssetRequest,
    ) -> Result<Asset, ApiError> {
        self.client
            .put(
                &format!("/clients/{}/assets/{}", client_id, asset_id),
                &request,
            )
            .await
    }

    /// Delete an asset
    pub async fn delete(&self, client_id: i64, asset_id: i64) -> Result<(), ApiError> {
        self.client
            .delete(&format!("/clients/{}/assets/{}", client_id, asset_id))
            .await
    }

    // =========================================================================
    // Asset valuations
    // =========================================================================

    /// List asset valuations
    pub async fn list_valuations(
        &self,
        client_id: i64,
        asset_id: i64,
    ) -> Result<PagedResponse<AssetValuation>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/assets/{}/valuations",
                client_id, asset_id
            ))
            .await
    }

    /// Get an asset valuation
    pub async fn get_valuation(
        &self,
        client_id: i64,
        asset_id: i64,
        valuation_id: i64,
    ) -> Result<AssetValuation, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/assets/{}/valuations/{}",
                client_id, asset_id, valuation_id
            ))
            .await
    }

    /// Create an asset valuation
    pub async fn create_valuation(
        &self,
        client_id: i64,
        asset_id: i64,
        valuation: AssetValuation,
    ) -> Result<AssetValuation, ApiError> {
        self.client
            .post(
                &format!("/clients/{}/assets/{}/valuations", client_id, asset_id),
                &valuation,
            )
            .await
    }

    /// Update an asset valuation
    pub async fn update_valuation(
        &self,
        client_id: i64,
        asset_id: i64,
        valuation_id: i64,
        valuation: AssetValuation,
    ) -> Result<AssetValuation, ApiError> {
        self.client
            .put(
                &format!(
                    "/clients/{}/assets/{}/valuations/{}",
                    client_id, asset_id, valuation_id
                ),
                &valuation,
            )
            .await
    }

    /// Delete an asset valuation
    pub async fn delete_valuation(
        &self,
        client_id: i64,
        asset_id: i64,
        valuation_id: i64,
    ) -> Result<(), ApiError> {
        self.client
            .delete(&format!(
                "/clients/{}/assets/{}/valuations/{}",
                client_id, asset_id, valuation_id
            ))
            .await
    }
}
