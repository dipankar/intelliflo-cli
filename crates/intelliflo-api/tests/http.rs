//! HTTP behaviour against a mock server: auth headers, retries, error mapping, dry run.

use intelliflo_api::{exit_code, ApiError, ClientOptions, IntellifloClient, RetryPolicy};
use intelliflo_config::Credentials;
use serde_json::{json, Value};
use std::time::Duration;
use wiremock::matchers::{body_string_contains, header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn fast_retries(max_retries: u32) -> RetryPolicy {
    RetryPolicy {
        max_retries,
        base_delay: Duration::from_millis(1),
        max_delay: Duration::from_millis(5),
        max_retry_after: Duration::from_secs(2),
    }
}

async fn setup(options: ClientOptions) -> (MockServer, IntellifloClient) {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .and(body_string_contains("grant_type=client_credentials"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "tok-123",
            "token_type": "Bearer",
            "expires_in": 3600
        })))
        .mount(&server)
        .await;
    let creds = Credentials::new(
        "cid".into(),
        "secret".into(),
        "apikey".into(),
        Some("42".into()),
    );
    let client = IntellifloClient::with_options(
        &format!("{}/v2", server.uri()),
        &server.uri(),
        creds,
        options,
    );
    (server, client)
}

fn opts(max_retries: u32) -> ClientOptions {
    ClientOptions {
        retry: fast_retries(max_retries),
        ..ClientOptions::default()
    }
}

fn hits(requests: &[Request], m: &str, p: &str) -> usize {
    requests
        .iter()
        .filter(|r| r.method.as_str() == m && r.url.path() == p)
        .count()
}

#[tokio::test]
async fn list_sends_auth_tenant_and_query_params() {
    let (server, client) = setup(opts(0)).await;
    Mock::given(method("GET"))
        .and(path("/v2/clients"))
        .and(header("authorization", "Bearer tok-123"))
        .and(header("x-api-key", "apikey"))
        .and(header("x-tenant-id", "42"))
        .and(query_param("$top", "5"))
        .and(query_param("filter", "a eq 'b c'"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"items": [{"id": 1}]})))
        .expect(1)
        .mount(&server)
        .await;

    let params = intelliflo_api::ListParams::new()
        .top(5)
        .filter("a eq 'b c'");
    let page: intelliflo_api::PagedResponse<Value> = client
        .get_with_params("/clients", &params.to_query_params())
        .await
        .expect("list succeeds");
    assert_eq!(page.items.len(), 1);
}

#[tokio::test]
async fn get_retries_transient_5xx_then_succeeds() {
    let (server, client) = setup(opts(3)).await;
    Mock::given(method("GET"))
        .and(path("/v2/clients/1"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/clients/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 1})))
        .mount(&server)
        .await;

    let v: Value = client.get("/clients/1").await.expect("eventually succeeds");
    assert_eq!(v["id"], 1);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(hits(&requests, "GET", "/v2/clients/1"), 3);
    // The token is fetched once and reused.
    assert_eq!(hits(&requests, "POST", "/connect/token"), 1);
}

#[tokio::test]
async fn gives_up_after_max_retries_with_network_exit_code() {
    let (server, client) = setup(opts(2)).await;
    Mock::given(method("GET"))
        .and(path("/v2/clients/1"))
        .respond_with(ResponseTemplate::new(502))
        .mount(&server)
        .await;

    let err = client.get::<Value>("/clients/1").await.unwrap_err();
    assert_eq!(err.exit_code(), exit_code::NETWORK);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(hits(&requests, "GET", "/v2/clients/1"), 3);
}

#[tokio::test]
async fn post_is_not_retried_on_503() {
    let (server, client) = setup(opts(3)).await;
    Mock::given(method("POST"))
        .and(path("/v2/clients"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&server)
        .await;

    let err = client
        .post::<Value, _>("/clients", &json!({"x": 1}))
        .await
        .unwrap_err();
    assert!(matches!(err, ApiError::ApiError { status: 503, .. }));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(hits(&requests, "POST", "/v2/clients"), 1);
}

#[tokio::test]
async fn rate_limit_honours_retry_after_then_reports() {
    let (server, client) = setup(opts(1)).await;
    Mock::given(method("GET"))
        .and(path("/v2/clients"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "1"))
        .mount(&server)
        .await;

    let started = std::time::Instant::now();
    let err = client.get::<Value>("/clients").await.unwrap_err();
    assert!(
        started.elapsed() >= Duration::from_secs(1),
        "waited for Retry-After"
    );
    assert_eq!(err.exit_code(), exit_code::RATE_LIMITED);
    assert_eq!(err.to_json()["retry_after_secs"], 1);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(hits(&requests, "GET", "/v2/clients"), 2);
}

#[tokio::test]
async fn not_found_and_validation_errors_map_cleanly() {
    let (server, client) = setup(opts(0)).await;
    Mock::given(method("GET"))
        .and(path("/v2/clients/9"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/v2/clients/9"))
        .respond_with(ResponseTemplate::new(422).set_body_json(json!({
            "message": "Invalid",
            "errors": [{"field": "person.lastName", "code": "Required", "message": "required"}]
        })))
        .mount(&server)
        .await;

    let err = client.get::<Value>("/clients/9").await.unwrap_err();
    assert_eq!(err.exit_code(), exit_code::NOT_FOUND);
    assert_eq!(err.to_json()["message"], "clients with id 9 not found");

    let err = client
        .put::<Value, _>("/clients/9", &json!({}))
        .await
        .unwrap_err();
    let j = err.to_json();
    assert_eq!(j["code"], "VALIDATION_FAILED");
    assert_eq!(j["validation_errors"][0]["field"], "person.lastName");
}

#[tokio::test]
async fn expired_token_is_refreshed_once_on_401() {
    let (server, client) = setup(opts(0)).await;
    Mock::given(method("GET"))
        .and(path("/v2/tenants/current"))
        .respond_with(ResponseTemplate::new(401))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/v2/tenants/current"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 42})))
        .mount(&server)
        .await;

    let v: Value = client.get("/tenants/current").await.unwrap();
    assert_eq!(v["id"], 42);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(hits(&requests, "POST", "/connect/token"), 2);
}

#[tokio::test]
async fn rejected_credentials_are_an_auth_error_without_echoing_body() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "error": "invalid_client",
            "debug": "client_secret=secret"
        })))
        .mount(&server)
        .await;
    let creds = Credentials::new("cid".into(), "secret".into(), "apikey".into(), None);
    let client = IntellifloClient::with_options(&server.uri(), &server.uri(), creds, opts(0));

    let err = client.check_auth().await.unwrap_err();
    assert_eq!(err.exit_code(), exit_code::AUTH);
    let message = err.to_string();
    assert!(message.contains("invalid_client"), "{message}");
    assert!(!message.contains("secret"), "{message}");
}

#[tokio::test]
async fn dry_run_describes_mutations_without_sending() {
    let (server, client) = setup(ClientOptions {
        dry_run: true,
        ..opts(0)
    })
    .await;

    let err = client.delete("/clients/7").await.unwrap_err();
    let ApiError::DryRun(request) = &err else {
        panic!("expected dry run, got {err:?}");
    };
    assert_eq!(err.exit_code(), exit_code::OK);
    assert_eq!(request["method"], "DELETE");
    assert!(request["url"].as_str().unwrap().ends_with("/v2/clients/7"));
    assert_eq!(request["headers"]["x-api-key"], "<redacted>");
    assert_eq!(request["headers"]["x-tenant-id"], "42");

    let requests = server.received_requests().await.unwrap();
    assert!(requests.is_empty(), "nothing should be sent: {requests:?}");
}
