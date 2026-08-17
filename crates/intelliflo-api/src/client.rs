//! Main Intelliflo API client

use crate::auth::TokenManager;
use crate::endpoints;
use crate::error::{ApiError, ApiErrorResponse};
use intelliflo_config::Credentials;
use reqwest::{Client, Method, Response, StatusCode};
use secrecy::ExposeSecret;
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Arc;
use tracing::{debug, instrument};

/// Main client for interacting with the Intelliflo API
pub struct IntellifloClient {
    http: Client,
    base_url: String,
    token_manager: Arc<TokenManager>,
}

impl IntellifloClient {
    /// Create a new API client
    pub fn new(base_url: &str, auth_url: &str, credentials: Credentials) -> Self {
        let http = Client::builder()
            .user_agent(concat!("intelliflo-cli/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("Failed to create HTTP client");

        let token_manager = Arc::new(TokenManager::new(credentials, auth_url));

        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            token_manager,
        }
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    // =========================================================================
    // Endpoint accessors
    // =========================================================================

    /// Access clients endpoint
    pub fn clients(&self) -> endpoints::clients::ClientsEndpoint<'_> {
        endpoints::clients::ClientsEndpoint::new(self)
    }

    /// Access leads endpoint
    pub fn leads(&self) -> endpoints::leads::LeadsEndpoint<'_> {
        endpoints::leads::LeadsEndpoint::new(self)
    }

    /// Access advisers endpoint
    pub fn advisers(&self) -> endpoints::advisers::AdvisersEndpoint<'_> {
        endpoints::advisers::AdvisersEndpoint::new(self)
    }

    /// Access plans endpoint
    pub fn plans(&self) -> endpoints::plans::PlansEndpoint<'_> {
        endpoints::plans::PlansEndpoint::new(self)
    }

    /// Access assets endpoint
    pub fn assets(&self) -> endpoints::assets::AssetsEndpoint<'_> {
        endpoints::assets::AssetsEndpoint::new(self)
    }

    /// Access funds endpoint
    pub fn funds(&self) -> endpoints::funds::FundsEndpoint<'_> {
        endpoints::funds::FundsEndpoint::new(self)
    }

    /// Access opportunities endpoint
    pub fn opportunities(&self) -> endpoints::opportunities::OpportunitiesEndpoint<'_> {
        endpoints::opportunities::OpportunitiesEndpoint::new(self)
    }

    /// Access service cases endpoint
    pub fn servicecases(&self) -> endpoints::servicecases::ServiceCasesEndpoint<'_> {
        endpoints::servicecases::ServiceCasesEndpoint::new(self)
    }

    /// Access quotes endpoint
    pub fn quotes(&self) -> endpoints::quotes::QuotesEndpoint<'_> {
        endpoints::quotes::QuotesEndpoint::new(self)
    }

    /// Access documents endpoint
    pub fn documents(&self) -> endpoints::documents::DocumentsEndpoint<'_> {
        endpoints::documents::DocumentsEndpoint::new(self)
    }

    /// Access fees endpoint
    pub fn fees(&self) -> endpoints::fees::FeesEndpoint<'_> {
        endpoints::fees::FeesEndpoint::new(self)
    }

    /// Access webhooks endpoint
    pub fn webhooks(&self) -> endpoints::webhooks::WebhooksEndpoint<'_> {
        endpoints::webhooks::WebhooksEndpoint::new(self)
    }

    /// Access tenants endpoint
    pub fn tenants(&self) -> endpoints::tenants::TenantsEndpoint<'_> {
        endpoints::tenants::TenantsEndpoint::new(self)
    }

    // =========================================================================
    // HTTP methods
    // =========================================================================

    /// Make a GET request
    #[instrument(skip(self), fields(url = %path))]
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, ApiError> {
        self.request(Method::GET, path).await
    }

    /// Make a GET request with query parameters
    #[instrument(skip(self, params), fields(url = %path))]
    pub async fn get_with_params<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(String, String)],
    ) -> Result<T, ApiError> {
        self.request_with_params(Method::GET, path, params).await
    }

    /// Make a POST request
    #[instrument(skip(self, body), fields(url = %path))]
    pub async fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        self.request_with_body(Method::POST, path, body).await
    }

    /// Make a PUT request
    #[instrument(skip(self, body), fields(url = %path))]
    pub async fn put<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        self.request_with_body(Method::PUT, path, body).await
    }

    /// Make a PATCH request
    #[instrument(skip(self, body), fields(url = %path))]
    pub async fn patch<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        self.request_with_body(Method::PATCH, path, body).await
    }

    /// Make a DELETE request
    #[instrument(skip(self), fields(url = %path))]
    pub async fn delete(&self, path: &str) -> Result<(), ApiError> {
        let response = self.send_request::<()>(Method::DELETE, path, None).await?;
        self.handle_empty_response(response).await
    }

    /// Make a HEAD request (exists check)
    #[instrument(skip(self), fields(url = %path))]
    pub async fn head(&self, path: &str) -> Result<bool, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let token = self.token_manager.get_token().await?;

        let response = self
            .http
            .head(&url)
            .bearer_auth(token.expose_secret())
            .header("x-api-key", self.token_manager.api_key().expose_secret())
            .send()
            .await?;

        match response.status() {
            StatusCode::OK | StatusCode::NO_CONTENT => Ok(true),
            StatusCode::NOT_FOUND => Ok(false),
            status => {
                let body = self.parse_error_body(response).await;
                Err(ApiError::from_response(status, body))
            }
        }
    }

    // =========================================================================
    // Internal helpers
    // =========================================================================

    /// Make a request and parse the JSON response
    async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
    ) -> Result<T, ApiError> {
        let response = self.send_request::<()>(method, path, None).await?;
        self.handle_json_response(response).await
    }

    /// Make a request with query parameters
    async fn request_with_params<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        params: &[(String, String)],
    ) -> Result<T, ApiError> {
        let url = if params.is_empty() {
            format!("{}{}", self.base_url, path)
        } else {
            let query = params
                .iter()
                .map(|(k, v)| format!("{}={}", k, urlencoding::encode(v)))
                .collect::<Vec<_>>()
                .join("&");
            format!("{}{}?{}", self.base_url, path, query)
        };

        let token = self.token_manager.get_token().await?;

        debug!("Request: {} {}", method, url);

        let response = self
            .http
            .request(method, &url)
            .bearer_auth(token.expose_secret())
            .header("x-api-key", self.token_manager.api_key().expose_secret())
            .header("Accept", "application/json")
            .send()
            .await?;

        self.handle_json_response(response).await
    }

    /// Make a request with a JSON body
    async fn request_with_body<T: DeserializeOwned, B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let response = self.send_request(method, path, Some(body)).await?;
        self.handle_json_response(response).await
    }

    /// Send an HTTP request
    async fn send_request<B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<Response, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let token = self.token_manager.get_token().await?;

        debug!("Request: {} {}", method, url);

        let mut request = self
            .http
            .request(method, &url)
            .bearer_auth(token.expose_secret())
            .header("x-api-key", self.token_manager.api_key().expose_secret())
            .header("Accept", "application/json");

        if let Some(tenant_id) = self.token_manager.tenant_id() {
            request = request.header("x-tenant-id", tenant_id);
        }

        if let Some(body) = body {
            request = request.json(body);
        }

        Ok(request.send().await?)
    }

    /// Handle a JSON response
    async fn handle_json_response<T: DeserializeOwned>(
        &self,
        response: Response,
    ) -> Result<T, ApiError> {
        let status = response.status();

        if status.is_success() {
            let body = response.text().await?;
            debug!("Response body: {}", &body[..body.len().min(500)]);
            Ok(serde_json::from_str(&body)?)
        } else {
            let body = self.parse_error_body(response).await;
            Err(ApiError::from_response(status, body))
        }
    }

    /// Handle an empty response (for DELETE, etc.)
    async fn handle_empty_response(&self, response: Response) -> Result<(), ApiError> {
        let status = response.status();

        if status.is_success() {
            Ok(())
        } else {
            let body = self.parse_error_body(response).await;
            Err(ApiError::from_response(status, body))
        }
    }

    /// Parse error response body
    async fn parse_error_body(&self, response: Response) -> ApiErrorResponse {
        let text = response.text().await.unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_else(|_| ApiErrorResponse {
            code: None,
            message: Some(text),
            details: None,
            errors: None,
        })
    }
}

impl std::fmt::Debug for IntellifloClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IntellifloClient")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}
