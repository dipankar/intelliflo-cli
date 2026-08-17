//! Service cases endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing service cases
pub struct ServiceCasesEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> ServiceCasesEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List service cases for a client
    pub async fn list(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<ServiceCase>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/servicecases", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a service case
    pub async fn get(&self, client_id: i64, case_id: i64) -> Result<ServiceCase, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/servicecases/{}",
                client_id, case_id
            ))
            .await
    }

    /// Create a service case
    pub async fn create(
        &self,
        client_id: i64,
        request: CreateServiceCaseRequest,
    ) -> Result<ServiceCase, ApiError> {
        self.client
            .post(&format!("/clients/{}/servicecases", client_id), &request)
            .await
    }

    /// Update a service case
    pub async fn update(
        &self,
        client_id: i64,
        case_id: i64,
        request: UpdateServiceCaseRequest,
    ) -> Result<ServiceCase, ApiError> {
        self.client
            .put(
                &format!("/clients/{}/servicecases/{}", client_id, case_id),
                &request,
            )
            .await
    }
}
