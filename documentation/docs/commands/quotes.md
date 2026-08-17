# quotes

Manage product quotes and results.

## Synopsis

```bash
intelliflo quotes <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List quotes for a client |
| `get` | Get a quote |
| `create` | Create a quote |
| `set-status` | Set quote status |
| `results` | List quote results |
| `benefits` | Get quote result benefits |

## List Quotes

```bash
intelliflo quotes list <CLIENT_ID> [OPTIONS]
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
# List quotes for client 12345
intelliflo quotes list 12345

# Filter by status
intelliflo quotes list 12345 --filter "status eq 'Draft'"
```

## Get Quote

```bash
intelliflo quotes get <CLIENT_ID> <QUOTE_ID>
```

### Example

```bash
intelliflo quotes get 12345 67890
```

## Create Quote

```bash
intelliflo quotes create <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo quotes create 12345 --data '{
  "quoteType": "LifeInsurance"
}'
```

## Set Quote Status

```bash
intelliflo quotes set-status <CLIENT_ID> <QUOTE_ID> <STATUS>
```

### Example

```bash
# Submit a quote
intelliflo quotes set-status 12345 67890 Submitted

# Cancel a quote
intelliflo quotes set-status 12345 67890 Cancelled
```

## List Quote Results

```bash
intelliflo quotes results <CLIENT_ID> <QUOTE_ID>
```

Lists all results (responses from providers) for a quote.

### Example

```bash
intelliflo quotes results 12345 67890
```

## Get Quote Result Benefits

```bash
intelliflo quotes benefits <CLIENT_ID> <QUOTE_ID> <RESULT_ID>
```

Gets the benefits for a specific quote result.

### Example

```bash
intelliflo quotes benefits 12345 67890 11111
```
