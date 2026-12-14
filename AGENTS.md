# AGENTS.md

Guidance for coding agents (and humans) working on intelliflo-cli, an unofficial Rust CLI for the Intelliflo Platform API. The binary is `intelliflo`.

## Commands

There is no CI workflow yet (see the open `ci` issue). Run these before opening a pull request:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Tests never call the real API. HTTP is mocked with `wiremock`, and the end-to-end tests run the binary with `assert_cmd`. The documentation site is MkDocs (`documentation/mkdocs.yml`).

## Layout

- `Cargo.toml`: workspace with three crates.
- `crates/intelliflo/`: the CLI binary.
  - `src/cli.rs`: clap definitions and global flags.
  - `src/commands/`: one module per command group (`clients.rs`, `plans.rs`, ...).
  - `src/output/`: JSON and table output.
  - `src/error.rs`: CLI errors and their codes and hints.
  - `tests/cli.rs`: end-to-end tests.
- `crates/intelliflo-api/`: the API client library.
  - `src/client.rs`: the HTTP client.
  - `src/retry.rs`: retries and backoff.
  - `src/pagination.rs`: paging.
  - `src/auth/`: OAuth client credentials and the token cache.
  - `src/endpoints/`: one module per API area.
  - `src/models/`: response types.
  - `src/error.rs`: `ApiError` and the `exit_code` constants.
  - `tests/http.rs`: wiremock tests.
- `crates/intelliflo-config/`: profiles, credentials files and environment variables (`INTELLIFLO_*`).
- `documentation/docs/`: user docs. `reference/exit-codes.md` and `reference/output-formats.md` describe the output contract.

## Conventions

- This CLI follows the shared agent-CLI contract: JSON on stdout, JSON errors on stderr, exit codes `0` ok, `1` general, `2` usage, `3` auth/config, `4` not found, `5` rate limited, `6` network. It also retries transient failures with backoff and supports a global `--dry-run` for mutating commands.
- Known differences from the shared contract:
  - The error envelope is `{"success": false, "error": {...}}`, with extra fields such as `type` and `status`.
  - HTTP 502/503/504 exit `6` once retries run out.

  Convergence is being discussed at https://github.com/dipankar/.github/discussions/3. Don't change the envelope or exit codes as a side effect of other work.
- If you change error codes, exit codes or output fields, update `documentation/docs/reference/` in the same PR.
- Never log or print secrets. Credentials are wrapped in `secrecy` types and `Debug` output is redacted, and there are tests for this.
- Retry rules live in `crates/intelliflo-api/src/retry.rs`: 429 is retried for every method, but 502/503/504 and timeouts only for idempotent methods (never POST or PATCH). Keep that distinction.

## What not to touch

- `README.md`: owned by the maintainer.
- `Cargo.toml` version fields and release tags: owned by the maintainer.
- Don't add tests that need real Intelliflo credentials. Live checks are tracked in `needs-live-verification` issues.

## Picking work

- Open issues labelled `agent-ready` name the files involved and say what "done" means: https://github.com/dipankar/intelliflo-cli/issues?q=is%3Aopen+label%3Aagent-ready
- Roadmap board: https://github.com/users/dipankar/projects/4
- Contribution guide: https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md

Comment on an issue to claim it before starting, and reference it in the pull request.
