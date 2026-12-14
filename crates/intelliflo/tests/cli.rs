//! End-to-end tests: run the binary against a mock Intelliflo API.

use assert_cmd::Command;
use serde_json::{json, Value};
use tempfile::TempDir;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

/// A command with an isolated config dir and no inherited INTELLIFLO_* vars.
fn bare_cmd(home: &TempDir) -> Command {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("intelliflo");
    for (key, _) in std::env::vars() {
        if key.starts_with("INTELLIFLO_") || key == "RUST_LOG" {
            cmd.env_remove(key);
        }
    }
    cmd.env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .env("INTELLIFLO_MAX_RETRIES", "0");
    cmd
}

/// A command with env-only credentials pointed at the mock server.
fn cmd(home: &TempDir, server: &MockServer) -> Command {
    let mut cmd = bare_cmd(home);
    cmd.env("INTELLIFLO_CLIENT_ID", "cid")
        .env("INTELLIFLO_CLIENT_SECRET", "super-secret-value")
        .env("INTELLIFLO_API_KEY", "api-key-value")
        .env("INTELLIFLO_API_URL", format!("{}/v2", server.uri()))
        .env("INTELLIFLO_AUTH_URL", server.uri());
    cmd
}

async fn server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "access_token": "tok", "token_type": "Bearer", "expires_in": 3600
        })))
        .mount(&server)
        .await;
    server
}

fn stderr_error(output: &std::process::Output) -> Value {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let line = stderr
        .lines()
        .rev()
        .find(|l| l.starts_with('{'))
        .unwrap_or_else(|| panic!("no JSON error on stderr: {stderr}"));
    serde_json::from_str(line).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn list_all_follows_pages_and_prints_envelope() {
    let server = server().await;
    for (skip, ids) in [("0", vec![1, 2]), ("2", vec![3, 4]), ("4", vec![5])] {
        let items: Vec<Value> = ids.iter().map(|id| json!({"id": id})).collect();
        Mock::given(method("GET"))
            .and(path("/v2/advisers"))
            .and(query_param("$skip", skip))
            .and(query_param("$top", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"items": items})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let home = TempDir::new().unwrap();
    let out = cmd(&home, &server)
        .args(["advisers", "list", "--top", "2", "--all"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let body: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(body["success"], true);
    assert_eq!(body["count"], 5);
    assert_eq!(body["has_more"], false);
    assert_eq!(body["data"][4]["id"], 5);
}

#[tokio::test(flavor = "multi_thread")]
async fn not_found_exits_4_with_json_error_on_stderr() {
    let server = server().await;
    Mock::given(method("GET"))
        .and(path("/v2/advisers/99"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;
    let home = TempDir::new().unwrap();
    let out = cmd(&home, &server)
        .args(["advisers", "get", "99"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(4));
    assert!(out.stdout.is_empty(), "stdout must be empty on error");
    let err = stderr_error(&out);
    assert_eq!(err["success"], false);
    assert_eq!(err["error"]["code"], "NOT_FOUND");
    assert!(err["error"]["message"].is_string());
    assert!(err["error"]["hint"].is_string());
}

#[tokio::test(flavor = "multi_thread")]
async fn rate_limited_exits_5() {
    let server = server().await;
    Mock::given(method("GET"))
        .and(path("/v2/tenants/current"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "30"))
        .mount(&server)
        .await;
    let home = TempDir::new().unwrap();
    let out = cmd(&home, &server)
        .args(["tenants", "current"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(5));
    assert_eq!(stderr_error(&out)["error"]["retry_after_secs"], 30);
}

#[tokio::test(flavor = "multi_thread")]
async fn dry_run_delete_sends_nothing_and_redacts_secrets() {
    let server = server().await;
    let home = TempDir::new().unwrap();
    let out = cmd(&home, &server)
        .args(["clients", "delete", "7", "--dry-run"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("api-key-value") && !stdout.contains("super-secret-value"));
    let body: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(body["data"]["dry_run"], true);
    assert_eq!(body["data"]["request"]["method"], "DELETE");
    let requests = server.received_requests().await.unwrap();
    assert!(requests.iter().all(|r| r.method.as_str() != "DELETE"));
}

#[test]
fn missing_credentials_exit_3() {
    let home = TempDir::new().unwrap();
    let out = bare_cmd(&home).args(["clients", "list"]).output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(stderr_error(&out)["error"]["code"], "AUTH_NOT_CONFIGURED");
}

#[test]
fn usage_errors_exit_2_with_json() {
    let home = TempDir::new().unwrap();
    for args in [
        vec!["clients", "get", "not-a-number"],
        vec!["clients", "list", "--top", "500"],
        vec!["--region", "eu", "clients", "list"],
        vec!["no-such-command"],
    ] {
        let out = bare_cmd(&home).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(
            stderr_error(&out)["error"]["code"],
            "USAGE_ERROR",
            "{args:?}"
        );
    }
}

#[test]
fn invalid_json_input_exits_2() {
    let home = TempDir::new().unwrap();
    let out = bare_cmd(&home)
        .env("INTELLIFLO_CLIENT_ID", "c")
        .env("INTELLIFLO_CLIENT_SECRET", "s")
        .env("INTELLIFLO_API_KEY", "k")
        .args(["clients", "create", "--data", "{not json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stderr_error(&out)["error"]["code"], "INVALID_JSON");
}

#[test]
fn help_version_and_completions_succeed() {
    let home = TempDir::new().unwrap();
    bare_cmd(&home).arg("--help").assert().success();
    bare_cmd(&home).arg("--version").assert().success();
    let out = bare_cmd(&home)
        .args(["completions", "bash"])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("intelliflo"));
}

#[test]
fn auth_status_reports_env_credentials_without_secrets() {
    let home = TempDir::new().unwrap();
    let out = bare_cmd(&home)
        .env("INTELLIFLO_CLIENT_ID", "cid")
        .env("INTELLIFLO_CLIENT_SECRET", "super-secret-value")
        .env("INTELLIFLO_API_KEY", "api-key-value")
        .args(["config", "auth", "status"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(!stdout.contains("super-secret-value") && !stdout.contains("api-key-value"));
    let body: Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(body["data"]["configured"], true);
    assert_eq!(body["data"]["credential_source"], "environment");
}

#[cfg(unix)]
#[test]
fn credentials_file_is_written_0600() {
    use std::os::unix::fs::PermissionsExt;
    let home = TempDir::new().unwrap();
    bare_cmd(&home)
        .args(["config", "profile", "create", "p1", "--client-id", "cid"])
        .assert()
        .success();
    bare_cmd(&home)
        .args([
            "config",
            "auth",
            "login",
            "--profile",
            "p1",
            "--client-secret",
            "s",
            "--api-key",
            "k",
        ])
        .assert()
        .success();
    let dir = home.path().join(".config").join("cli");
    for file in ["config.toml", "credentials.toml"] {
        let path = std::fs::read_dir(home.path().join(".config"))
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path().join(file))
            .find(|p| p.exists())
            .unwrap_or_else(|| dir.join(file));
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "{}", path.display());
    }
}
