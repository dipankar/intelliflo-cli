# assets

Manage client assets and valuations.

## Synopsis

```bash
intelliflo assets <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List assets for a client |
| `get` | Get an asset by ID |
| `create` | Create a new asset |
| `update` | Update an asset |
| `delete` | Delete an asset |
| `valuations` | List asset valuations |

## List Assets

```bash
intelliflo assets list <CLIENT_ID> [OPTIONS]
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
# List assets for client 12345
intelliflo assets list 12345

# Filter by asset type
intelliflo assets list 12345 --filter "assetType eq 'Property'"
```

## Get Asset

```bash
intelliflo assets get <CLIENT_ID> <ASSET_ID>
```

### Example

```bash
intelliflo assets get 12345 67890
```

## Create Asset

```bash
intelliflo assets create <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo assets create 12345 --data '{
  "assetType": "Property",
  "description": "Main Residence",
  "currentValue": {"value": 450000, "currency": "GBP"}
}'
```

## Update Asset

```bash
intelliflo assets update <CLIENT_ID> <ASSET_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo assets update 12345 67890 --data '{
  "currentValue": {"value": 475000, "currency": "GBP"}
}'
```

## Delete Asset

```bash
intelliflo assets delete <CLIENT_ID> <ASSET_ID>
```

### Example

```bash
intelliflo assets delete 12345 67890
```

## Asset Valuations

```bash
intelliflo assets valuations <CLIENT_ID> <ASSET_ID>
```

Lists valuation history for an asset.

### Example

```bash
intelliflo assets valuations 12345 67890
```
