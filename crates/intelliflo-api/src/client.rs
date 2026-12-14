//! Main Intelliflo API client

use crate::auth::TokenManager;
use crate::endpoints;
use crate::error::{ApiError, ApiErrorResponse};
use crate::retry::{self, RetryPolicy};
use intelliflo_config::Credentials;
use reqwest::{Client, Method, Response, StatusCode};
use secrecy::ExposeSecret;
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tracing::{debug, instrument, warn};

/// Default timeout for a whole request (connect + send + receive).
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
/// Default timeout for establishing a TCP/TLS connection.
pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Transport options for [`IntellifloClient`].
#[derive(Debug, Clone)]
pub struct ClientOptions {
    /// Timeout for a whole request.
    pub timeout: Duration,
    /// Timeout for establishing a connection.
    pub connect_timeout: Duration,
    /// Retry policy for transient failures.
    pub retry: RetryPolicy,
    /// When set, mutating requests (POST/PUT/PATCH/DELETE) are not sent; they
    /// fail with [`ApiError::DryRun`] describing the request instead.
    pub dry_run: bool,
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self {
            timeout: DEFAULT_TIMEOUT,
            connect_timeout: DEFAULT_CONNECT_TIMEOUT,
            retry: RetryPolicy::default(),
            dry_run: false,
        }
    }
}

/// Main client for interacting with the Intelliflo API
pub struct IntellifloClient {
    http: Client,
    base_url: String,
    token_manager: Arc<TokenManager>,
    options: ClientOptions,
}

impl IntellifloClient {
    /// Create a new API client with default options
    pub fn new(base_url: &str, auth_url: &str, credentials: Credentials) -> Self {
        Self::with_options(base_url, auth_url, credentials, ClientOptions::default())
    }

    /// Create a new API client with explicit timeouts, retries and dry-run mode
    pub fn with_options(
        base_url: &str,
        auth_url: &str,
        credentials: Credentials,
        options: ClientOptions,
    ) -> Self {
        let http = Client::builder()
            .user_agent(concat!("intelliflo-cli/", env!("CARGO_PKG_VERSION")))
            .timeout(options.timeout)
            .connect_timeout(options.connect_timeout)
            .build()
            .expect("Failed to create HTTP client");

        let token_manager = Arc::new(TokenManager::new(
            credentials,
            auth_url,
            http.clone(),
            options.retry.clone(),
        ));

        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            token_manager,
            options,
        }
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Whether the client is in dry-run mode
    pub fn is_dry_run(&self) -> bool {
        self.options.dry_run
    }

    /// Fetch (or reuse) an access token. Useful to verify credentials.
    pub async fn check_auth(&self) -> Result<(), ApiError> {
        self.token_manager.get_token().await.map(|_| ())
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
        let response = self.send(Method::GET, path, &[], None).await?;
        self.handle_json_response(path, response).await
    }

    /// Make a GET request with query parameters
    #[instrument(skip(self, params), fields(url = %path))]
    pub async fn get_with_params<T: DeserializeOwned>(
        &self,
        path: &str,
        params: &[(String, String)],
    ) -> Result<T, ApiError> {
        let response = self.send(Method::GET, path, params, None).await?;
        self.handle_json_response(path, response).await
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
        let response = self.send(Method::DELETE, path, &[], None).await?;
        let status = response.status();
        if status.is_success() {
            Ok(())
        } else {
            Err(self.error_from_response(path, response).await)
        }
    }

    /// Make a HEAD request (exists check)
    #[instrument(skip(self), fields(url = %path))]
    pub async fn head(&self, path: &str) -> Result<bool, ApiError> {
        let response = self.send(Method::HEAD, path, &[], None).await?;
        match response.status() {
            s if s.is_success() => Ok(true),
            StatusCode::NOT_FOUND => Ok(false),
            _ => Err(self.error_from_response(path, response).await),
        }
    }

    // =========================================================================
    // Internal helpers
    // =========================================================================

    async fn request_with_body<T: DeserializeOwned, B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> Result<T, ApiError> {
        let body = serde_json::to_value(body)?;
        let response = self.send(method, path, &[], Some(&body)).await?;
        self.handle_json_response(path, response).await
    }

    /// Build the full URL for a path and query parameters.
    pub fn build_url(&self, path: &str, params: &[(String, String)]) -> String {
        let mut url = format!("{}{}", self.base_url, path);
        if !params.is_empty() {
            let query = params
                .iter()
                .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
                .collect::<Vec<_>>()
                .join("&");
            url.push(if path.contains('?') { '&' } else { '?' });
            url.push_str(&query);
        }
        url
    }

    /// Send a request with auth headers, retrying transient failures.
    ///
    /// Returns the final response (success or not); transport errors that
    /// survive the retry policy are returned as [`ApiError::NetworkError`].
    async fn send(
        &self,
        method: Method,
        path: &str,
        params: &[(String, String)],
        body: Option<&serde_json::Value>,
    ) -> Result<Response, ApiError> {
        let url = self.build_url(path, params);

        if self.options.dry_run && !matches!(method, Method::GET | Method::HEAD) {
            let mut headers = serde_json::json!({
                "Authorization": "Bearer <redacted>",
                "x-api-key": "<redacted>",
                "Accept": "application/json",
            });
            if body.is_some() {
                headers["Content-Type"] = "application/json".into();
            }
            if let Some(tenant_id) = self.token_manager.tenant_id() {
                headers["x-tenant-id"] = tenant_id.into();
            }
            return Err(ApiError::DryRun(serde_json::json!({
                "method": method.as_str(),
                "url": url,
                "headers": headers,
                "body": body,
            })));
        }

        let mut attempt = 0u32;
        let mut reauthenticated = false;
        loop {
            let token = self.token_manager.get_token().await?;
            debug!("Request: {} {} (attempt {})", method, url, attempt + 1);

            let mut request = self
                .http
                .request(method.clone(), &url)
                .bearer_auth(token.expose_secret())
                .header("x-api-key", self.token_manager.api_key().expose_secret())
                .header("Accept", "application/json");
            if let Some(tenant_id) = self.token_manager.tenant_id() {
                request = request.header("x-tenant-id", tenant_id);
            }
            if let Some(body) = body {
                request = request.json(body);
            }

            match request.send().await {
                Ok(response) => {
                    let status = response.status();
                    if status == StatusCode::UNAUTHORIZED && !reauthenticated {
                        // The cached token may have been revoked or expired early:
                        // fetch a fresh one once. A 401 means nothing was processed.
                        debug!("401 from API; refreshing token and retrying once");
                        reauthenticated = true;
                        self.token_manager.invalidate().await;
                        continue;
                    }
                    if retry::should_retry_status(&method, status) {
                        let retry_after = retry::parse_retry_after(response.headers());
                        if let Some(wait) = self.options.retry.delay(attempt, retry_after) {
                            warn!(
                                "{} {} returned {}; retrying in {:?}",
                                method, path, status, wait
                            );
                            tokio::time::sleep(wait).await;
                            attempt += 1;
                            continue;
                        }
                    }
                    return Ok(response);
                }
                Err(err) => {
                    if retry::should_retry_error(&method, &err) {
                        if let Some(wait) = self.options.retry.delay(attempt, None) {
                            warn!(
                                "{} {} failed ({}); retrying in {:?}",
                                method, path, err, wait
                            );
                            tokio::time::sleep(wait).await;
                            attempt += 1;
                            continue;
                        }
                    }
                    return Err(ApiError::NetworkError(err));
                }
            }
        }
    }

    /// Handle a JSON response
    async fn handle_json_response<T: DeserializeOwned>(
        &self,
        path: &str,
        response: Response,
    ) -> Result<T, ApiError> {
        if !response.status().is_success() {
            return Err(self.error_from_response(path, response).await);
        }
        let body = response.text().await?;
        debug!("Response body: {}", truncate(&body, 500));
        // Some write endpoints answer 204 / an empty body.
        if body.trim().is_empty() {
            return Ok(serde_json::from_value(serde_json::Value::Null)?);
        }
        Ok(serde_json::from_str(&body)?)
    }

    /// Turn a non-success response into an [`ApiError`].
    async fn error_from_response(&self, path: &str, response: Response) -> ApiError {
        let status = response.status();
        let retry_after = retry::parse_retry_after(response.headers());
        let text = response.text().await.unwrap_or_default();
        debug!("Error response ({}): {}", status, truncate(&text, 500));
        let body = serde_json::from_str(&text).unwrap_or_else(|_| ApiErrorResponse {
            message: (!text.trim().is_empty()).then(|| truncate(&text, 500).to_string()),
            ..Default::default()
        });
        ApiError::from_http(status, path, body, retry_after)
    }
}

/// Truncate to at most `max` bytes without splitting a UTF-8 character.
fn truncate(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

impl std::fmt::Debug for IntellifloClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IntellifloClient")
            .field("base_url", &self.base_url)
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::truncate;

    #[test]
    fn truncate_respects_char_boundaries() {
        assert_eq!(truncate("abc", 10), "abc");
        assert_eq!(truncate("£££", 3), "£");
        assert_eq!(truncate("a£", 2), "a");
    }
}
