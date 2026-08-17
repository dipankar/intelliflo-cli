//! Advisers endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing advisers
pub struct AdvisersEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> AdvisersEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List advisers with optional filtering and pagination
    pub async fn list(&self, params: ListParams) -> Result<PagedResponse<Adviser>, ApiError> {
        self.client
            .get_with_params("/advisers", &params.to_query_params())
            .await
    }

    /// Get an adviser by ID
    pub async fn get(&self, id: i64) -> Result<Adviser, ApiError> {
        self.client.get(&format!("/advisers/{}", id)).await
    }

    /// Check if an adviser exists
    pub async fn exists(&self, id: i64) -> Result<bool, ApiError> {
        self.client.head(&format!("/advisers/{}", id)).await
    }
}
