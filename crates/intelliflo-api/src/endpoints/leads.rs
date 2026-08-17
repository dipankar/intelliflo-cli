//! Leads endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing leads
pub struct LeadsEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> LeadsEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List leads with optional filtering and pagination
    pub async fn list(&self, params: ListParams) -> Result<PagedResponse<Lead>, ApiError> {
        self.client
            .get_with_params("/leads", &params.to_query_params())
            .await
    }

    /// Get a lead by ID
    pub async fn get(&self, id: i64) -> Result<Lead, ApiError> {
        self.client.get(&format!("/leads/{}", id)).await
    }

    /// Check if a lead exists
    pub async fn exists(&self, id: i64) -> Result<bool, ApiError> {
        self.client.head(&format!("/leads/{}", id)).await
    }

    /// Create a new lead
    pub async fn create(&self, request: CreateLeadRequest) -> Result<Lead, ApiError> {
        self.client.post("/leads", &request).await
    }

    /// Update a lead
    pub async fn update(&self, id: i64, request: UpdateLeadRequest) -> Result<Lead, ApiError> {
        self.client.put(&format!("/leads/{}", id), &request).await
    }

    /// Delete a lead
    pub async fn delete(&self, id: i64) -> Result<(), ApiError> {
        self.client.delete(&format!("/leads/{}", id)).await
    }

    // =========================================================================
    // Lead sub-resources
    // =========================================================================

    /// List lead addresses
    pub async fn list_addresses(&self, lead_id: i64) -> Result<PagedResponse<Address>, ApiError> {
        self.client
            .get(&format!("/leads/{}/addresses", lead_id))
            .await
    }

    /// List lead contact details
    pub async fn list_contacts(
        &self,
        lead_id: i64,
    ) -> Result<PagedResponse<ContactDetail>, ApiError> {
        self.client
            .get(&format!("/leads/{}/contactdetails", lead_id))
            .await
    }

    /// List lead opportunities
    pub async fn list_opportunities(
        &self,
        lead_id: i64,
    ) -> Result<PagedResponse<Opportunity>, ApiError> {
        self.client
            .get(&format!("/leads/{}/opportunities", lead_id))
            .await
    }
}
