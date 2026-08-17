# Intelliflo CLI

[![Rust](https://img.shields.io/badge/rust-1.75+-orange.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Build Status](https://img.shields.io/github/actions/workflow/status/intelliflo/intelliflo-cli/ci.yml?branch=main)](https://github.com/intelliflo/intelliflo-cli/actions)
[![Crates.io](https://img.shields.io/crates/v/intelliflo)](https://crates.io/crates/intelliflo)
[![Downloads](https://img.shields.io/crates/d/intelliflo)](https://crates.io/crates/intelliflo)

A powerful command-line interface for the Intelliflo Platform API, optimized for both human users and AI agent integration.

## Features

- **AI-Optimized Output** - JSON-first design with structured errors for seamless AI agent integration
- **Multi-Region Support** - Full support for UK (`gb`) and US (`us`) API regions
- **Comprehensive Coverage** - 100% API coverage across all Intelliflo Platform endpoints
- **Profile Management** - Multiple named profiles for different environments and tenants
- **Secure Credentials** - OAuth2 client credentials flow with automatic token refresh
- **OData Filtering** - Full OData query support for filtering and sorting
- **Multiple Output Formats** - JSON (default) or human-readable tables

## Quick Start

### Installation

```bash
# Install from crates.io
cargo install intelliflo

# Or build from source
git clone https://github.com/intelliflo/intelliflo-cli.git
cd intelliflo-cli
cargo install --path crates/intelliflo
```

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
| `--verbose` | - | Enable verbose output |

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

## AI Agent Integration

The CLI is designed for seamless integration with AI agents and automation tools:

```bash
# JSON output is machine-readable
intelliflo clients get 12345 | jq '.person.firstName'

# Check if resource exists (returns {"exists": true/false})
intelliflo clients exists 12345

# Structured error responses
intelliflo clients get 99999999
# {"type":"api_error","message":"Not found","code":"NOT_FOUND","status":404}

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
| 0 | Success |
| 1 | API error (check JSON output for details) |
| 2 | Configuration error |
| 3 | Invalid input |
| 4 | IO error |
| 5 | JSON parsing error |
| 6 | Output error |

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

### Project Structure

```
intelliflo-cli/
├── crates/
│   ├── intelliflo/           # CLI binary and command handlers
│   │   ├── src/
│   │   │   ├── cli.rs        # Clap command definitions
│   │   │   ├── commands/     # Command implementations
│   │   │   ├── context.rs    # Runtime context
│   │   │   ├── error.rs      # CLI error types
│   │   │   └── output/       # Output formatting (JSON/table)
│   │   └── Cargo.toml
│   ├── intelliflo-api/       # API client library
│   │   ├── src/
│   │   │   ├── client.rs     # HTTP client
│   │   │   ├── auth/         # OAuth2 authentication
│   │   │   ├── endpoints/    # API endpoint implementations
│   │   │   └── models/       # API data models
│   │   └── Cargo.toml
│   └── intelliflo-config/    # Configuration management
│       ├── src/
│       │   ├── lib.rs        # Config loading/saving
│       │   ├── profile.rs    # Profile management
│       │   └── env.rs        # Environment variables
│       └── Cargo.toml
├── Cargo.toml                # Workspace configuration
└── README.md
```

### Architecture

The CLI follows a modular architecture with three main crates:

- **`intelliflo`** - The CLI binary, using Clap for argument parsing and providing command implementations
- **`intelliflo-api`** - Standalone API client library with OAuth2 authentication and full API coverage
- **`intelliflo-config`** - Configuration management with profile support and secure credential storage

## API Regions

| Region | API URL | Auth URL |
|--------|---------|----------|
| UK (default) | `https://api.gb.intelliflo.net/v2` | `https://identity.gb.intelliflo.net` |
| US | `https://api.us.intelliflo.net/v2` | `https://identity.us.intelliflo.net` |

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.
