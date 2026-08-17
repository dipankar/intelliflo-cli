# funds

Manage funds, sectors, and providers.

## Synopsis

```bash
intelliflo funds <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List funds |
| `get` | Get a fund by ID |
| `create` | Create a fund (non-feed only) |
| `update` | Update a fund (non-feed only) |
| `sectors` | List fund sectors |
| `providers` | List fund providers |
| `product-providers` | List product providers |

## List Funds

```bash
intelliflo funds list [OPTIONS]
```

### Options

| Option | Description | Default |
|--------|-------------|---------|
| `--filter <EXPR>` | OData filter expression | None |
| `--top <N>` | Number of results to return | 25 |
| `--skip <N>` | Number of results to skip | 0 |
| `--order-by <FIELD>` | Field to order by | None |

### Examples

```bash
# List funds
intelliflo funds list

# Filter by name
intelliflo funds list --filter "contains(name, 'Global')"

# Filter by sector
intelliflo funds list --filter "sector/id eq 100"

# Sort by name
intelliflo funds list --order-by "name asc"
```

## Get Fund

```bash
intelliflo funds get <ID>
```

### Example

```bash
intelliflo funds get 12345
```

## Create Fund

```bash
intelliflo funds create [OPTIONS]
```

!!! note
    Fund creation is only available for non-feed (manually managed) funds.

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo funds create --data '{
  "name": "Custom Global Fund",
  "isin": "GB00XXXXXXXX",
  "sector": {"id": 100}
}'
```

## Update Fund

```bash
intelliflo funds update <ID> [OPTIONS]
```

!!! note
    Fund updates are only available for non-feed (manually managed) funds.

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo funds update 12345 --data '{
  "name": "Updated Fund Name"
}'
```

## List Sectors

```bash
intelliflo funds sectors
```

Lists all available fund sectors.

### Example

```bash
intelliflo funds sectors
```

## List Providers

```bash
intelliflo funds providers
```

Lists all fund providers.

### Example

```bash
intelliflo funds providers
```

## List Product Providers

```bash
intelliflo funds product-providers [OPTIONS]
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
intelliflo funds product-providers --top 50
```
