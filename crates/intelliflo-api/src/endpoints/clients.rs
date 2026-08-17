//! Clients endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing clients
pub struct ClientsEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> ClientsEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List clients with optional filtering and pagination
    pub async fn list(&self, params: ListParams) -> Result<PagedResponse<Client>, ApiError> {
        self.client
            .get_with_params("/clients", &params.to_query_params())
            .await
    }

    /// Get a client by ID
    pub async fn get(&self, id: i64) -> Result<Client, ApiError> {
        self.client.get(&format!("/clients/{}", id)).await
    }

    /// Check if a client exists
    pub async fn exists(&self, id: i64) -> Result<bool, ApiError> {
        self.client.head(&format!("/clients/{}", id)).await
    }

    /// Create a new client
    pub async fn create(&self, request: CreateClientRequest) -> Result<Client, ApiError> {
        self.client.post("/clients", &request).await
    }

    /// Update a client
    pub async fn update(&self, id: i64, request: UpdateClientRequest) -> Result<Client, ApiError> {
        self.client.put(&format!("/clients/{}", id), &request).await
    }

    /// Patch a client (partial update)
    pub async fn patch(&self, id: i64, data: serde_json::Value) -> Result<Client, ApiError> {
        self.client.patch(&format!("/clients/{}", id), &data).await
    }

    /// Delete a client
    pub async fn delete(&self, id: i64) -> Result<(), ApiError> {
        self.client.delete(&format!("/clients/{}", id)).await
    }

    /// List client segments
    pub async fn list_segments(&self) -> Result<PagedResponse<ClientSegment>, ApiError> {
        self.client.get("/clients/client_segments").await
    }

    // =========================================================================
    // Client sub-resources
    // =========================================================================

    /// List client addresses
    pub async fn list_addresses(&self, client_id: i64) -> Result<PagedResponse<Address>, ApiError> {
        self.client
            .get(&format!("/clients/{}/addresses", client_id))
            .await
    }

    /// Get a client address
    pub async fn get_address(&self, client_id: i64, address_id: i64) -> Result<Address, ApiError> {
        self.client
            .get(&format!("/clients/{}/addresses/{}", client_id, address_id))
            .await
    }

    /// Create a client address
    pub async fn create_address(
        &self,
        client_id: i64,
        address: Address,
    ) -> Result<Address, ApiError> {
        self.client
            .post(&format!("/clients/{}/addresses", client_id), &address)
            .await
    }

    /// Update a client address
    pub async fn update_address(
        &self,
        client_id: i64,
        address_id: i64,
        address: Address,
    ) -> Result<Address, ApiError> {
        self.client
            .put(
                &format!("/clients/{}/addresses/{}", client_id, address_id),
                &address,
            )
            .await
    }

    /// Delete a client address
    pub async fn delete_address(&self, client_id: i64, address_id: i64) -> Result<(), ApiError> {
        self.client
            .delete(&format!("/clients/{}/addresses/{}", client_id, address_id))
            .await
    }

    /// List client contact details
    pub async fn list_contacts(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<ContactDetail>, ApiError> {
        self.client
            .get(&format!("/clients/{}/contactdetails", client_id))
            .await
    }

    /// Create a client contact detail
    pub async fn create_contact(
        &self,
        client_id: i64,
        contact: ContactDetail,
    ) -> Result<ContactDetail, ApiError> {
        self.client
            .post(&format!("/clients/{}/contactdetails", client_id), &contact)
            .await
    }

    /// List client dependants
    pub async fn list_dependants(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<Dependant>, ApiError> {
        self.client
            .get(&format!("/clients/{}/dependants", client_id))
            .await
    }

    /// List client employments
    pub async fn list_employments(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<Employment>, ApiError> {
        self.client
            .get(&format!("/clients/{}/employments", client_id))
            .await
    }

    /// List client incomes
    pub async fn list_incomes(&self, client_id: i64) -> Result<PagedResponse<Income>, ApiError> {
        self.client
            .get(&format!("/clients/{}/incomes", client_id))
            .await
    }

    /// List client expenditures
    pub async fn list_expenditures(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<Expenditure>, ApiError> {
        self.client
            .get(&format!("/clients/{}/expenditures", client_id))
            .await
    }

    /// List client vulnerabilities
    pub async fn list_vulnerabilities(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<Vulnerability>, ApiError> {
        self.client
            .get(&format!("/clients/{}/vulnerabilities", client_id))
            .await
    }

    /// List client marketing preferences
    pub async fn list_marketing_preferences(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<MarketingPreference>, ApiError> {
        self.client
            .get(&format!("/clients/{}/marketingpreferences", client_id))
            .await
    }

    /// List client relationships
    pub async fn list_relationships(
        &self,
        client_id: i64,
    ) -> Result<PagedResponse<Relationship>, ApiError> {
        self.client
            .get(&format!("/clients/{}/relationships", client_id))
            .await
    }
}
