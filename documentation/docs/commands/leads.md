# leads

Manage sales leads and their opportunities.

## Synopsis

```bash
intelliflo leads <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List leads with optional filtering |
| `get` | Get a lead by ID |
| `exists` | Check if a lead exists |
| `create` | Create a new lead |
| `update` | Update a lead |
| `delete` | Delete a lead |
| `opportunities` | List opportunities for a lead |

## List Leads

```bash
intelliflo leads list [OPTIONS]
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
# List first 10 leads
intelliflo leads list --top 10

# Filter by status
intelliflo leads list --filter "status eq 'New'"

# Filter by source
intelliflo leads list --filter "source eq 'Website'"

# Sort by creation date
intelliflo leads list --order-by "createdAt desc"
```

## Get Lead

```bash
intelliflo leads get <ID>
```

### Example

```bash
intelliflo leads get 12345
```

## Check Lead Exists

```bash
intelliflo leads exists <ID>
```

### Example

```bash
intelliflo leads exists 12345
```

Output:
```json
{"exists": true}
```

## Create Lead

```bash
intelliflo leads create [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo leads create --data '{
  "firstName": "John",
  "lastName": "Smith",
  "email": "john.smith@example.com",
  "source": "Website"
}'
```

## Update Lead

```bash
intelliflo leads update <ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo leads update 12345 --data '{
  "status": "Qualified"
}'
```

## Delete Lead

```bash
intelliflo leads delete <ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### Example

```bash
intelliflo leads delete 12345 --force
```

## List Lead Opportunities

```bash
intelliflo leads opportunities <LEAD_ID>
```

### Example

```bash
intelliflo leads opportunities 12345
```
