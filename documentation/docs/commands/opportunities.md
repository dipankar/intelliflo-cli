# opportunities

Manage opportunities, campaigns, and propositions.

## Synopsis

```bash
intelliflo opportunities <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list-client` | List opportunities for a client |
| `list-lead` | List opportunities for a lead |
| `get-client` | Get a client opportunity |
| `create-client` | Create an opportunity for a client |
| `types` | List opportunity types |
| `statuses` | List opportunity statuses |
| `campaigns` | List campaigns |
| `campaign-types` | List campaign types |
| `campaign-channels` | List campaign channels |
| `propositions` | List propositions |

## List Client Opportunities

```bash
intelliflo opportunities list-client <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--filter <EXPR>` | OData filter expression | None |
| `--top <N>` | Number of results to return | 25 |
| `--skip <N>` | Number of results to skip | 0 |
| `--order-by <FIELD>` | Field to order by | None |

### Example

```bash
intelliflo opportunities list-client 12345

# Filter by status
intelliflo opportunities list-client 12345 --filter "status eq 'Open'"
```

## List Lead Opportunities

```bash
intelliflo opportunities list-lead <LEAD_ID> [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--filter <EXPR>` | OData filter expression | None |
| `--top <N>` | Number of results to return | 25 |
| `--skip <N>` | Number of results to skip | 0 |
| `--order-by <FIELD>` | Field to order by | None |

### Example

```bash
intelliflo opportunities list-lead 12345
```

## Get Client Opportunity

```bash
intelliflo opportunities get-client <CLIENT_ID> <OPPORTUNITY_ID>
```

### Example

```bash
intelliflo opportunities get-client 12345 67890
```

## Create Client Opportunity

```bash
intelliflo opportunities create-client <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo opportunities create-client 12345 --data '{
  "type": {"id": 1},
  "status": "Open",
  "value": {"value": 10000, "currency": "GBP"}
}'
```

## List Opportunity Types

```bash
intelliflo opportunities types
```

Lists all available opportunity types.

### Example

```bash
intelliflo opportunities types
```

## List Opportunity Statuses

```bash
intelliflo opportunities statuses
```

Lists all available opportunity statuses.

### Example

```bash
intelliflo opportunities statuses
```

## List Campaigns

```bash
intelliflo opportunities campaigns
```

Lists all marketing campaigns.

### Example

```bash
intelliflo opportunities campaigns
```

## List Campaign Types

```bash
intelliflo opportunities campaign-types
```

Lists all campaign types.

### Example

```bash
intelliflo opportunities campaign-types
```

## List Campaign Channels

```bash
intelliflo opportunities campaign-channels
```

Lists all campaign channels.

### Example

```bash
intelliflo opportunities campaign-channels
```

## List Propositions

```bash
intelliflo opportunities propositions
```

Lists all propositions.

### Example

```bash
intelliflo opportunities propositions
```
