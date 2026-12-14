# Command Reference

The Intelliflo CLI provides commands for all Intelliflo Platform API resources.

## Global Options

All commands support these global options:

| Option | Environment Variable | Description |
|--------|---------------------|-------------|
| `--format <FORMAT>` | `INTELLIFLO_FORMAT` | Output format: `json` (default, or `default_format` from config) or `table` |
| `--profile <PROFILE>` | `INTELLIFLO_PROFILE` | Configuration profile to use |
| `--region <REGION>` | `INTELLIFLO_REGION` | API region: `uk` (or `gb`) or `us`; other values are rejected |
| `--dry-run` | `INTELLIFLO_DRY_RUN` | Print the request a create/update/delete would send (secrets redacted) instead of sending it |
| `--timeout <SECS>` | `INTELLIFLO_TIMEOUT` | Request timeout in seconds (default 30) |
| `--max-retries <N>` | `INTELLIFLO_MAX_RETRIES` | Retries for 429, 502/503/504 and connection errors (default 3; 0 disables) |
| `-v`, `--verbose` | - | Debug logging on stderr (secrets are not logged) |
| `--help` | - | Show help information |
| `--version` | - | Show version information |

List commands also accept `--filter`, `--order-by`, `--top` (1-100), `--skip`, `--all` and `--limit`; see [Pagination & Filtering](../guides/pagination-filtering.md).

Shell completions: `intelliflo completions <bash|zsh|fish|elvish|powershell>`.

## Commands

### Client Management

| Command | Description |
|---------|-------------|
| [`clients`](clients.md) | Manage CRM clients and sub-resources |
| [`leads`](leads.md) | Manage sales leads |
| [`advisers`](advisers.md) | View adviser information |

### Financial Data

| Command | Description |
|---------|-------------|
| [`plans`](plans.md) | Manage financial plans, holdings, contributions |
| [`assets`](assets.md) | Manage client assets and valuations |
| [`funds`](funds.md) | Browse funds, sectors, and providers |
| [`quotes`](quotes.md) | Manage product quotes |
| [`fees`](fees.md) | Manage client and plan fees |

### Sales & Service

| Command | Description |
|---------|-------------|
| [`opportunities`](opportunities.md) | Manage opportunities, campaigns, propositions |
| [`servicecases`](servicecases.md) | Manage service cases |

### Documents & Integration

| Command | Description |
|---------|-------------|
| [`documents`](documents.md) | Manage client documents |
| [`webhooks`](webhooks.md) | Manage webhook subscriptions |

### System

| Command | Description |
|---------|-------------|
| [`tenants`](tenants.md) | View tenant information |
| [`config`](config.md) | Manage CLI configuration |

## Common Patterns

### List Operations

Most list commands support these options:

```bash
intelliflo <resource> list \
  --filter "fieldName eq 'value'" \
  --top 25 \
  --skip 0 \
  --order-by "field desc"
```

### CRUD Operations

Standard operations for most resources:

```bash
# List
intelliflo <resource> list

# Get
intelliflo <resource> get <id>

# Check exists
intelliflo <resource> exists <id>

# Create
intelliflo <resource> create --data '{...}'
intelliflo <resource> create --file data.json
intelliflo <resource> create --stdin

# Update (full)
intelliflo <resource> update <id> --data '{...}'

# Update (partial)
intelliflo <resource> update <id> --patch --data '{...}'

# Delete
intelliflo <resource> delete <id>
intelliflo <resource> delete <id> --force
```

### Nested Resources

Many resources have sub-resources:

```bash
# Client addresses
intelliflo clients addresses list <client_id>
intelliflo clients addresses get <client_id> <address_id>
intelliflo clients addresses create <client_id> --data '{...}'

# Plan holdings
intelliflo plans holdings <client_id> <plan_id>
```

## Getting Help

Use `--help` with any command:

```bash
# General help
intelliflo --help

# Command help
intelliflo clients --help

# Subcommand help
intelliflo clients addresses --help
```
