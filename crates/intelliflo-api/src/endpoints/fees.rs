//! Fees endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing fees
pub struct FeesEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> FeesEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List fees for a client
    pub async fn list_for_client(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Fee>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/fees", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a client fee
    pub async fn get_for_client(&self, client_id: i64, fee_id: i64) -> Result<Fee, ApiError> {
        self.client
            .get(&format!("/clients/{}/fees/{}", client_id, fee_id))
            .await
    }

    /// Create a fee for a client
    pub async fn create_for_client(
        &self,
        client_id: i64,
        request: CreateFeeRequest,
    ) -> Result<Fee, ApiError> {
        self.client
            .post(&format!("/clients/{}/fees", client_id), &request)
            .await
    }

    /// Update a client fee
    pub async fn update_for_client(
        &self,
        client_id: i64,
        fee_id: i64,
        request: UpdateFeeRequest,
    ) -> Result<Fee, ApiError> {
        self.client
            .put(&format!("/clients/{}/fees/{}", client_id, fee_id), &request)
            .await
    }

    // =========================================================================
    // Plan fees
    // =========================================================================

    /// List fees for a plan
    pub async fn list_for_plan(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Fee>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/fees",
                client_id, plan_id
            ))
            .await
    }

    /// Get a plan fee
    pub async fn get_for_plan(
        &self,
        client_id: i64,
        plan_id: i64,
        fee_id: i64,
    ) -> Result<Fee, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/fees/{}",
                client_id, plan_id, fee_id
            ))
            .await
    }

    /// Link a fee to a plan
    pub async fn link_to_plan(
        &self,
        client_id: i64,
        plan_id: i64,
        fee_id: i64,
    ) -> Result<Fee, ApiError> {
        self.client
            .post(
                &format!(
                    "/clients/{}/plans/{}/fees/{}",
                    client_id, plan_id, fee_id
                ),
                &serde_json::json!({}),
            )
            .await
    }

    /// Unlink a fee from a plan
    pub async fn unlink_from_plan(
        &self,
        client_id: i64,
        plan_id: i64,
        fee_id: i64,
    ) -> Result<(), ApiError> {
        self.client
            .delete(&format!(
                "/clients/{}/plans/{}/fees/{}",
                client_id, plan_id, fee_id
            ))
            .await
    }
}
