//! Opportunities endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing opportunities
pub struct OpportunitiesEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> OpportunitiesEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    // =========================================================================
    // Client opportunities
    // =========================================================================

    /// List opportunities for a client
    pub async fn list_for_client(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Opportunity>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/opportunities", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a client opportunity
    pub async fn get_for_client(
        &self,
        client_id: i64,
        opportunity_id: i64,
    ) -> Result<Opportunity, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/opportunities/{}",
                client_id, opportunity_id
            ))
            .await
    }

    /// Create an opportunity for a client
    pub async fn create_for_client(
        &self,
        client_id: i64,
        request: CreateOpportunityRequest,
    ) -> Result<Opportunity, ApiError> {
        self.client
            .post(&format!("/clients/{}/opportunities", client_id), &request)
            .await
    }

    /// Update a client opportunity
    pub async fn update_for_client(
        &self,
        client_id: i64,
        opportunity_id: i64,
        request: UpdateOpportunityRequest,
    ) -> Result<Opportunity, ApiError> {
        self.client
            .put(
                &format!("/clients/{}/opportunities/{}", client_id, opportunity_id),
                &request,
            )
            .await
    }

    // =========================================================================
    // Lead opportunities
    // =========================================================================

    /// List opportunities for a lead
    pub async fn list_for_lead(
        &self,
        lead_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Opportunity>, ApiError> {
        self.client
            .get_with_params(
                &format!("/leads/{}/opportunities", lead_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a lead opportunity
    pub async fn get_for_lead(
        &self,
        lead_id: i64,
        opportunity_id: i64,
    ) -> Result<Opportunity, ApiError> {
        self.client
            .get(&format!(
                "/leads/{}/opportunities/{}",
                lead_id, opportunity_id
            ))
            .await
    }

    /// Create an opportunity for a lead
    pub async fn create_for_lead(
        &self,
        lead_id: i64,
        request: CreateOpportunityRequest,
    ) -> Result<Opportunity, ApiError> {
        self.client
            .post(&format!("/leads/{}/opportunities", lead_id), &request)
            .await
    }

    // =========================================================================
    // Opportunity types
    // =========================================================================

    /// List opportunity types
    pub async fn list_types(&self) -> Result<PagedResponse<OpportunityType>, ApiError> {
        self.client.get("/opportunities/types").await
    }

    /// Get an opportunity type
    pub async fn get_type(&self, id: i64) -> Result<OpportunityType, ApiError> {
        self.client
            .get(&format!("/opportunities/types/{}", id))
            .await
    }

    // =========================================================================
    // Opportunity statuses
    // =========================================================================

    /// List opportunity statuses
    pub async fn list_statuses(&self) -> Result<PagedResponse<OpportunityStatus>, ApiError> {
        self.client.get("/opportunities/statuses").await
    }

    // =========================================================================
    // Campaigns
    // =========================================================================

    /// List campaigns
    pub async fn list_campaigns(&self) -> Result<PagedResponse<Campaign>, ApiError> {
        self.client.get("/opportunities/campaigns").await
    }

    // =========================================================================
    // Campaign types
    // =========================================================================

    /// List campaign types
    pub async fn list_campaign_types(&self) -> Result<PagedResponse<CampaignType>, ApiError> {
        self.client.get("/opportunities/campaigntypes").await
    }

    // =========================================================================
    // Campaign channels
    // =========================================================================

    /// List campaign channels
    pub async fn list_campaign_channels(&self) -> Result<PagedResponse<CampaignChannel>, ApiError> {
        self.client.get("/opportunities/campaignchannels").await
    }

    // =========================================================================
    // Propositions
    // =========================================================================

    /// List propositions
    pub async fn list_propositions(&self) -> Result<PagedResponse<Proposition>, ApiError> {
        self.client.get("/opportunities/propositions").await
    }
}
