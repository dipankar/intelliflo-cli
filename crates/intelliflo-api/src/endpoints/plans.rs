//! Plans endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing plans
pub struct PlansEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> PlansEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// Get a plan by ID (global lookup)
    pub async fn get(&self, plan_id: i64) -> Result<Plan, ApiError> {
        self.client.get(&format!("/plans/{}", plan_id)).await
    }

    /// Check if a plan exists (global lookup)
    pub async fn exists(&self, plan_id: i64) -> Result<bool, ApiError> {
        self.client.head(&format!("/plans/{}", plan_id)).await
    }

    /// List plans for a client
    pub async fn list_for_client(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Plan>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/plans", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a client's plan by ID
    pub async fn get_for_client(&self, client_id: i64, plan_id: i64) -> Result<Plan, ApiError> {
        self.client
            .get(&format!("/clients/{}/plans/{}", client_id, plan_id))
            .await
    }

    /// Check if a client's plan exists
    pub async fn exists_for_client(&self, client_id: i64, plan_id: i64) -> Result<bool, ApiError> {
        self.client
            .head(&format!("/clients/{}/plans/{}", client_id, plan_id))
            .await
    }

    /// Create a plan for a client
    pub async fn create(
        &self,
        client_id: i64,
        request: CreatePlanRequest,
    ) -> Result<Plan, ApiError> {
        self.client
            .post(&format!("/clients/{}/plans", client_id), &request)
            .await
    }

    /// Update a client's plan
    pub async fn update(
        &self,
        client_id: i64,
        plan_id: i64,
        request: UpdatePlanRequest,
    ) -> Result<Plan, ApiError> {
        self.client
            .put(
                &format!("/clients/{}/plans/{}", client_id, plan_id),
                &request,
            )
            .await
    }

    /// Patch a client's plan (partial update)
    pub async fn patch(
        &self,
        client_id: i64,
        plan_id: i64,
        data: serde_json::Value,
    ) -> Result<Plan, ApiError> {
        self.client
            .patch(&format!("/clients/{}/plans/{}", client_id, plan_id), &data)
            .await
    }

    /// Delete a client's plan
    pub async fn delete(&self, client_id: i64, plan_id: i64) -> Result<(), ApiError> {
        self.client
            .delete(&format!("/clients/{}/plans/{}", client_id, plan_id))
            .await
    }

    // =========================================================================
    // Plan sub-resources
    // =========================================================================

    /// List plan holdings
    pub async fn list_holdings(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Holding>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/holdings",
                client_id, plan_id
            ))
            .await
    }

    /// Get a plan holding
    pub async fn get_holding(
        &self,
        client_id: i64,
        plan_id: i64,
        holding_id: i64,
    ) -> Result<Holding, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/holdings/{}",
                client_id, plan_id, holding_id
            ))
            .await
    }

    /// List plan contributions
    pub async fn list_contributions(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Contribution>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/contributions",
                client_id, plan_id
            ))
            .await
    }

    /// List plan withdrawals
    pub async fn list_withdrawals(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Withdrawal>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/withdrawals",
                client_id, plan_id
            ))
            .await
    }

    /// List plan valuations
    pub async fn list_valuations(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Valuation>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/valuations",
                client_id, plan_id
            ))
            .await
    }

    /// List plan beneficiaries
    pub async fn list_beneficiaries(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Beneficiary>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/beneficiaries",
                client_id, plan_id
            ))
            .await
    }

    /// List plan charges
    pub async fn list_charges(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Charge>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/charges",
                client_id, plan_id
            ))
            .await
    }

    /// List plan transactions
    pub async fn list_transactions(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Transaction>, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/plans/{}/transactions",
                client_id, plan_id
            ))
            .await
    }

    /// List plan fees
    pub async fn list_fees(
        &self,
        client_id: i64,
        plan_id: i64,
    ) -> Result<PagedResponse<Fee>, ApiError> {
        self.client
            .get(&format!("/clients/{}/plans/{}/fees", client_id, plan_id))
            .await
    }
}
