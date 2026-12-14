# Intelliflo CLI

Welcome to the Intelliflo CLI documentation. This command-line interface wraps the Intelliflo Platform API, designed for both human users and AI agent integration.

!!! note
    Unofficial. Not affiliated with or endorsed by Intelliflo.

## Features

<div class="grid cards" markdown>

-   :material-robot:{ .lg .middle } **AI-Optimized**

    ---

    JSON-first output with structured errors and exit codes for AI agents and scripts

-   :material-earth:{ .lg .middle } **Multi-Region**

    ---

    UK and US API regions

-   :material-check-all:{ .lg .middle } **14 Command Groups**

    ---

    advisers, assets, clients, config, documents, fees, funds, leads, opportunities, plans, quotes, servicecases, tenants, webhooks

-   :material-account-multiple:{ .lg .middle } **Profile Management**

    ---

    Multiple named profiles for different environments and tenants

</div>

## Quick Example

```bash
# Configure the CLI
intelliflo config profile create production --client-id YOUR_CLIENT_ID --region uk
intelliflo config auth login --client-secret YOUR_SECRET --api-key YOUR_API_KEY

# List clients
intelliflo clients list --top 10

# Get a specific client
intelliflo clients get 12345

# Filter with OData
intelliflo clients list --filter "person.firstName eq 'John'"
```

## Getting Started

New to Intelliflo CLI? Start here:

1. **[Installation](getting-started/installation.md)** - Install the CLI on your system
2. **[Configuration](getting-started/configuration.md)** - Set up profiles and credentials
3. **[Quick Start](getting-started/quickstart.md)** - Run your first commands

## Command Reference

The CLI provides commands for all Intelliflo Platform resources:

| Command | Description |
|---------|-------------|
| [`clients`](commands/clients.md) | Manage CRM clients and sub-resources |
| [`leads`](commands/leads.md) | Manage sales leads |
| [`advisers`](commands/advisers.md) | View adviser information |
| [`plans`](commands/plans.md) | Manage financial plans |
| [`assets`](commands/assets.md) | Manage client assets |
| [`funds`](commands/funds.md) | Browse funds and providers |
| [`opportunities`](commands/opportunities.md) | Manage opportunities and campaigns |
| [`servicecases`](commands/servicecases.md) | Manage service cases |
| [`quotes`](commands/quotes.md) | Manage product quotes |
| [`documents`](commands/documents.md) | Manage documents |
| [`fees`](commands/fees.md) | Manage fees |
| [`webhooks`](commands/webhooks.md) | Manage webhook subscriptions |
| [`tenants`](commands/tenants.md) | View tenant information |
| [`config`](commands/config.md) | Manage CLI configuration |

## Guides

- **[Authentication](guides/authentication.md)** - OAuth2 client credentials flow explained
- **[Pagination & Filtering](guides/pagination-filtering.md)** - Navigate large datasets with OData
- **[AI Agent Integration](guides/ai-agent-integration.md)** - Use the CLI with AI agents
- **[Scripting](guides/scripting.md)** - Automate workflows with shell scripts

## API Regions

| Region | API URL |
|--------|---------|
| UK (default) | `https://api.gb.intelliflo.net/v2` |
| US | `https://api.us.intelliflo.net/v2` |

## License

This project is licensed under the MIT License.
