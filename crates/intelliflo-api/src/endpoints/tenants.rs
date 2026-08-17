//! Tenants endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;

/// Endpoint for tenant information
pub struct TenantsEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> TenantsEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// Get the current tenant
    pub async fn get_current(&self) -> Result<Tenant, ApiError> {
        self.client.get("/tenants/current").await
    }

    /// Get a tenant by ID
    pub async fn get(&self, id: i64) -> Result<Tenant, ApiError> {
        self.client.get(&format!("/tenants/{}", id)).await
    }
}
