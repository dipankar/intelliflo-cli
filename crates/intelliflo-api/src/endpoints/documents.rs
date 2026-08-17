//! Documents endpoint

use crate::client::IntellifloClient;
use crate::error::ApiError;
use crate::models::*;
use crate::pagination::{ListParams, PagedResponse};

/// Endpoint for managing documents
pub struct DocumentsEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> DocumentsEndpoint<'a> {
    pub fn new(client: &'a IntellifloClient) -> Self {
        Self { client }
    }

    /// List documents for a client
    pub async fn list(
        &self,
        client_id: i64,
        params: ListParams,
    ) -> Result<PagedResponse<Document>, ApiError> {
        self.client
            .get_with_params(
                &format!("/clients/{}/documents", client_id),
                &params.to_query_params(),
            )
            .await
    }

    /// Get a document
    pub async fn get(&self, client_id: i64, document_id: i64) -> Result<Document, ApiError> {
        self.client
            .get(&format!(
                "/clients/{}/documents/{}",
                client_id, document_id
            ))
            .await
    }

    /// Update document metadata
    pub async fn update(
        &self,
        client_id: i64,
        document_id: i64,
        request: UpdateDocumentRequest,
    ) -> Result<Document, ApiError> {
        self.client
            .put(
                &format!("/clients/{}/documents/{}", client_id, document_id),
                &request,
            )
            .await
    }

    // Note: Upload and download require special handling with multipart/form-data
    // and binary streams. These would be implemented separately.

    // =========================================================================
    // Document folders
    // =========================================================================

    /// List document folders
    pub async fn list_folders(&self) -> Result<PagedResponse<DocumentFolder>, ApiError> {
        self.client.get("/documentfolders").await
    }
}
