# Intelliflo CLI

A command-line interface for the Intelliflo Platform API (the UK financial-adviser CRM), with JSON-first output for scripts and AI agents.

> Unofficial. Not affiliated with or endorsed by Intelliflo.

[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

## Features

- **AI-friendly output** - JSON by default, with structured errors and distinct exit codes
- **Multi-region** - UK (`uk`, default) and US (`us`) API regions
- **14 command groups** - `advisers`, `assets`, `clients`, `config`, `documents`, `fees`, `funds`, `leads`, `opportunities`, `plans`, `quotes`, `servicecases`, `tenants`, `webhooks` (see [API coverage](documentation/docs/reference/api-coverage.md) for the endpoints wrapped)
- **Profiles** - multiple named profiles for different environments and tenants
- **OAuth2 client credentials** - automatic token refresh; credentials file written with `0600` permissions on Unix
- **OData filtering and paging** - `--filter`, `--order-by`, `--top`, `--skip`, plus `--all` / `--limit` to follow pages
- **Resilient HTTP** - timeouts, and retries with backoff on 429/502/503/504 and connection errors (honouring `Retry-After`; POST/PATCH are not retried after the server may have acted)
- **Safe previews** - `--dry-run` prints the request a create/update/delete would send, with secrets redacted
- **Output formats** - JSON (default) or human-readable tables; shell completions via `intelliflo completions <shell>`

## Quick Start

### Installation

Not published on crates.io. Install from GitHub with Cargo (Rust 1.75+):

```bash
cargo install --git https://github.com/dipankar/intelliflo-cli intelliflo

# Or build from source
git clone https://github.com/dipankar/intelliflo-cli.git
cd intelliflo-cli
cargo install --path crates/intelliflo
```

You need your own Intelliflo developer credentials (client ID, client secret, API key).

### Configuration

```bash
# Create a profile
intelliflo config profile create production \
  --client-id your-client-id \
  --region uk

# Set credentials
intelliflo config auth login \
  --profile production \
  --client-secret your-secret \
  --api-key your-api-key

# Set as default profile
intelliflo config profile use production
```

### First Commands

```bash
# Get current tenant info
intelliflo tenants current

# List clients
intelliflo clients list --top 10

# Get a specific client
intelliflo clients get 12345

# Filter clients with OData
intelliflo clients list --filter "person.firstName eq 'John'"
```

## Commands

| Command | Description |
|---------|-------------|
| `clients` | Manage CRM clients and sub-resources (addresses, contacts, etc.) |
| `leads` | Manage sales leads and their opportunities |
| `advisers` | View adviser information |
| `plans` | Manage financial plans, holdings, contributions, withdrawals |
| `assets` | Manage client assets and valuations |
| `funds` | Browse funds, sectors, and providers |
| `opportunities` | Manage opportunities, campaigns, and propositions |
| `servicecases` | Manage service cases |
| `quotes` | Manage product quotes and results |
| `documents` | Manage client documents |
| `fees` | Manage client and plan fees |
| `webhooks` | Manage webhook subscriptions |
| `tenants` | View tenant information |
| `config` | Manage CLI configuration and profiles |

Use `intelliflo <command> --help` for detailed usage of each command.

## Global Options

| Option | Environment Variable | Description |
|--------|---------------------|-------------|
| `--format` | `INTELLIFLO_FORMAT` | Output format: `json` (default) or `table` |
| `--profile` | `INTELLIFLO_PROFILE` | Configuration profile to use |
| `--region` | `INTELLIFLO_REGION` | API region: `uk` or `us` |
| `--dry-run` | `INTELLIFLO_DRY_RUN` | Show mutating requests instead of sending them |
| `--timeout` | `INTELLIFLO_TIMEOUT` | Request timeout in seconds (default 30) |
| `--max-retries` | `INTELLIFLO_MAX_RETRIES` | Retries for transient failures (default 3) |
| `--verbose` | - | Debug logging on stderr (secrets are not logged) |

## Environment Variables

| Variable | Description |
|----------|-------------|
| `INTELLIFLO_CLIENT_ID` | OAuth client ID |
| `INTELLIFLO_CLIENT_SECRET` | OAuth client secret |
| `INTELLIFLO_API_KEY` | API key for request authentication |
| `INTELLIFLO_TENANT_ID` | Tenant ID (optional) |
| `INTELLIFLO_REGION` | Default API region (`uk` or `us`) |
| `INTELLIFLO_PROFILE` | Default profile name |
| `INTELLIFLO_FORMAT` | Default output format |
| `INTELLIFLO_AUTH_URL` | Custom auth URL (advanced) |
| `INTELLIFLO_API_URL` | Custom API base URL (advanced) |

The three credential variables alone are enough to run commands; no profile is required. Check what will be used with `intelliflo config auth status` (add `--check` to request a token).

## AI Agent Integration

The CLI is designed to be called by AI agents and automation tools:

```bash
# JSON output is machine-readable
intelliflo clients get 12345 | jq '.data.person.firstName'

# Check if resource exists (returns {"success": true, "exists": true/false})
intelliflo clients exists 12345

# Fetch every page of a list
intelliflo clients list --all --top 100

# Errors: one JSON line on stderr, plus a distinct exit code (here 4)
intelliflo clients get 99999999
# {"success":false,"error":{"code":"NOT_FOUND","message":"clients with id 99999999 not found","hint":"...","type":"not_found","status":404}}

# Preview a write without sending it
intelliflo clients delete 12345 --dry-run

# Create from JSON data
intelliflo clients create --data '{"person":{"firstName":"John","lastName":"Doe"}}'

# Or from file
intelliflo clients create --file client.json

# Or from stdin
echo '{"person":{"firstName":"Jane"}}' | intelliflo clients create --stdin
```

### Exit Codes

| Code | Description |
|------|-------------|
| 0 | Success (including `--dry-run`) |
| 1 | General or API error (400, 409, 422, 500) |
| 2 | Usage error: invalid arguments or input JSON |
| 3 | Auth or configuration error (401/403, missing or rejected credentials) |
| 4 | Not found (404) |
| 5 | Rate limited (429, after retries) |
| 6 | Network error or timeout (including 502/503/504 after retries) |

Error codes and fields are listed in [exit-codes.md](documentation/docs/reference/exit-codes.md).

## Examples

### Client Management

```bash
# List clients with pagination
intelliflo clients list --top 25 --skip 50

# Filter by segment
intelliflo clients list --filter "segment eq 'Gold'"

# Order results
intelliflo clients list --order-by "createdAt desc"

# Create a client
intelliflo clients create --data '{
  "person": {
    "title": "Mr",
    "firstName": "John",
    "lastName": "Smith"
  }
}'

# Update with PATCH (partial update)
intelliflo clients update 12345 --patch --data '{"segment": "Platinum"}'

# Manage sub-resources
intelliflo clients addresses list 12345
intelliflo clients contacts create 12345 --file contact.json
```

### Plan Management

```bash
# List plans for a client
intelliflo plans list 12345 --top 10

# Get plan details
intelliflo plans get 12345 67890

# View holdings
intelliflo plans holdings 12345 67890

# View contributions
intelliflo plans contributions 12345 67890
```

### Document Management

```bash
# List documents
intelliflo documents list 12345

# Get document metadata
intelliflo documents get 12345 98765

# List document folders
intelliflo documents folders
```

### Webhook Subscriptions

```bash
# List webhooks
intelliflo webhooks list

# Create a webhook
intelliflo webhooks create --data '{
  "url": "https://example.com/webhook",
  "events": ["client.created", "client.updated"]
}'

# Delete a webhook
intelliflo webhooks delete 12345
```

## Development

### Prerequisites

- Rust 1.75 or later
- Cargo

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Run with verbose logging
RUST_LOG=debug cargo run -- clients list
```

### Architecture

The workspace has three crates (details in [architecture.md](documentation/docs/contributing/architecture.md)):

- **`intelliflo`** - The CLI binary, using Clap for argument parsing and providing command implementations
- **`intelliflo-api`** - Standalone API client library with OAuth2 authentication and typed endpoint modules
- **`intelliflo-config`** - Configuration management with profile support and credential storage

## API Regions

| Region | API URL | Auth URL |
|--------|---------|----------|
| UK (default) | `https://api.gb.intelliflo.net/v2` | `https://identity.gb.intelliflo.net` |
| US | `https://api.us.intelliflo.net/v2` | `https://identity.us.intelliflo.net` |

## Documentation

Full documentation (command reference, guides, exit codes, environment variables) lives in [`documentation/docs`](documentation/docs). To browse it locally:

```bash
pip install mkdocs-material
cd documentation && mkdocs serve
```

## Contributing

Issues and pull requests are welcome at [github.com/dipankar/intelliflo-cli](https://github.com/dipankar/intelliflo-cli/issues). See the [development guide](documentation/docs/contributing/development.md).

## Releasing

Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading, bump `version` in the workspace `Cargo.toml`, and merge that to `main`.
Then tag the merge commit and push the tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
The release workflow creates the GitHub Release with that `CHANGELOG.md` section as its notes, and fails if the section is missing.

## License

MIT - see [LICENSE](LICENSE).
