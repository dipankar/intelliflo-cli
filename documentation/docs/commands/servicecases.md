# servicecases

Manage service cases.

## Synopsis

```bash
intelliflo servicecases <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List service cases for a client |
| `get` | Get a service case |
| `create` | Create a service case |
| `update` | Update a service case |

## List Service Cases

```bash
intelliflo servicecases list <CLIENT_ID> [OPTIONS]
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
# List service cases for client 12345
intelliflo servicecases list 12345

# Filter by status
intelliflo servicecases list 12345 --filter "status eq 'Open'"

# Filter by type
intelliflo servicecases list 12345 --filter "caseType eq 'Complaint'"
```

## Get Service Case

```bash
intelliflo servicecases get <CLIENT_ID> <CASE_ID>
```

### Example

```bash
intelliflo servicecases get 12345 67890
```

## Create Service Case

```bash
intelliflo servicecases create <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo servicecases create 12345 --data '{
  "caseType": "Query",
  "subject": "Investment query",
  "description": "Client has questions about their portfolio"
}'
```

## Update Service Case

```bash
intelliflo servicecases update <CLIENT_ID> <CASE_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo servicecases update 12345 67890 --data '{
  "status": "Resolved",
  "resolution": "Explained portfolio allocation to client"
}'
```
