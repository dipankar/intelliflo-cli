# documents

Manage client documents.

## Synopsis

```bash
intelliflo documents <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List documents for a client |
| `get` | Get a document |
| `update` | Update document metadata |
| `folders` | List document folders |

## List Documents

```bash
intelliflo documents list <CLIENT_ID> [OPTIONS]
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
# List documents for client 12345
intelliflo documents list 12345

# Filter by folder
intelliflo documents list 12345 --filter "folder/id eq 100"

# Sort by upload date
intelliflo documents list 12345 --order-by "uploadedAt desc"
```

## Get Document

```bash
intelliflo documents get <CLIENT_ID> <DOCUMENT_ID>
```

Gets document metadata.

### Example

```bash
intelliflo documents get 12345 67890
```

Output:
```json
{
  "id": 67890,
  "name": "Annual Review 2024.pdf",
  "folder": {"id": 100, "name": "Reports"},
  "uploadedAt": "2024-01-15T10:30:00Z",
  "size": 1048576
}
```

## Update Document

```bash
intelliflo documents update <CLIENT_ID> <DOCUMENT_ID> [OPTIONS]
```

Updates document metadata (name, folder, etc.).

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo documents update 12345 67890 --data '{
  "name": "Annual Review 2024 - Final.pdf",
  "folder": {"id": 200}
}'
```

## List Folders

```bash
intelliflo documents folders
```

Lists all available document folders.

### Example

```bash
intelliflo documents folders
```

Output:
```json
{
  "items": [
    {"id": 100, "name": "Reports"},
    {"id": 200, "name": "Contracts"},
    {"id": 300, "name": "Correspondence"}
  ]
}
```
