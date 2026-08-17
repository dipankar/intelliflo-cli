//! Webhooks endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::PagedResponse;

/// Endpoint for managing webhooks
pub struct WebhooksEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> WebhooksEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List webhook subscriptions
    pub async fn list(&self) -> Result<PagedResponse<Webhook>, ApiError> {
        self.client.get("/hub/webhooks").await
    }

    /// Get a webhook subscription
    pub async fn get(&self, id: i64) -> Result<Webhook, ApiError> {
        self.client.get(&format!("/hub/webhooks/{}", id)).await
    }

    /// Create or update a webhook subscription
    pub async fn create(&self, request: CreateWebhookRequest) -> Result<Webhook, ApiError> {
        self.client.post("/hub/webhooks", &request).await
    }

    /// Delete a webhook subscription
    pub async fn delete(&self, id: i64) -> Result<(), ApiError> {
        self.client.delete(&format!("/hub/webhooks/{}", id)).await
    }

    /// WebSub subscribe/unsubscribe
    pub async fn websub(&self, request: WebSubRequest) -> Result<(), ApiError> {
        // WebSub uses form-encoded data, would need special handling
        self.client.post("/hub", &request).await
    }
}
