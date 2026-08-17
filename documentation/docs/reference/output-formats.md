# Output Formats

The Intelliflo CLI supports two output formats: JSON (default) and table.

## JSON Format

JSON is the default output format, optimized for parsing and AI agent integration.

### Specifying JSON Format

```bash
# Default (JSON)
intelliflo clients get 12345

# Explicit
intelliflo clients get 12345 --format json

# Via environment
export INTELLIFLO_FORMAT=json
intelliflo clients get 12345
```

### Single Resource Response

```json
{
  "id": 12345,
  "href": "/clients/12345",
  "person": {
    "title": "Mr",
    "firstName": "John",
    "lastName": "Smith",
    "dateOfBirth": "1980-01-15"
  },
  "segment": "Gold",
  "status": "Active",
  "createdAt": "2024-01-15T10:30:00Z",
  "updatedAt": "2024-06-20T14:45:00Z"
}
```

### List Response

```json
{
  "items": [
    {
      "id": 12345,
      "person": {
        "firstName": "John",
        "lastName": "Smith"
      },
      "segment": "Gold"
    },
    {
      "id": 12346,
      "person": {
        "firstName": "Jane",
        "lastName": "Doe"
      },
      "segment": "Standard"
    }
  ],
  "count": 150,
  "hasMore": true
}
```

| Field | Type | Description |
|-------|------|-------------|
| `items` | Array | List of resources |
| `count` | Integer | Total count of matching resources |
| `hasMore` | Boolean | Whether more items exist beyond current page |

### Exists Response

```json
{"exists": true}
```

or

```json
{"exists": false}
```

### Error Response

```json
{
  "type": "api_error",
  "message": "Not found",
  "code": "NOT_FOUND",
  "status": 404
}
```

| Field | Type | Description |
|-------|------|-------------|
| `type` | String | Error category |
| `message` | String | Human-readable error message |
| `code` | String | Machine-readable error code |
| `status` | Integer | HTTP status code (for API errors) |

### Error Types

| Type | Description |
|------|-------------|
| `api_error` | Error from the Intelliflo API |
| `oauth_error` | Authentication/token error |
| `configuration_error` | CLI configuration issue |
| `input_error` | Invalid command input |
| `io_error` | File/network IO error |
| `json_error` | JSON parsing error |
| `output_error` | Output formatting error |

### Success Message Response

```json
{
  "success": true,
  "message": "Client 12345 deleted successfully"
}
```

## Table Format

Table format provides human-readable output for terminal display.

### Specifying Table Format

```bash
intelliflo clients list --format table

# Via environment
export INTELLIFLO_FORMAT=table
intelliflo clients list
```

### Table Output Example

```
+-------+------------+-----------+----------+--------+
| ID    | First Name | Last Name | Segment  | Status |
+-------+------------+-----------+----------+--------+
| 12345 | John       | Smith     | Gold     | Active |
| 12346 | Jane       | Doe       | Standard | Active |
| 12347 | Bob        | Wilson    | Platinum | Active |
+-------+------------+-----------+----------+--------+

Showing 3 of 150 results
```

### Table Features

- Auto-sized columns based on content
- Truncation of long values
- Row count summary
- Color-coded output (when terminal supports it)

## Data Types

### Date/Time

All dates are in ISO 8601 format:

```json
{
  "createdAt": "2024-01-15T10:30:00Z",
  "dateOfBirth": "1980-01-15"
}
```

### Money

Monetary values include currency:

```json
{
  "amount": {
    "value": 50000.00,
    "currency": "GBP"
  }
}
```

### Resource References

References to other resources use the ResourceRef format:

```json
{
  "client": {
    "id": 12345,
    "href": "/clients/12345"
  }
}
```

### Nullable Fields

Optional fields may be `null` or omitted:

```json
{
  "id": 12345,
  "middleName": null,
  "segment": "Gold"
}
```

## Processing Output

### With jq

```bash
# Get specific field
intelliflo clients get 12345 | jq '.person.firstName'

# Filter list
intelliflo clients list | jq '.items[] | select(.segment == "Gold")'

# Transform output
intelliflo clients list | jq '[.items[] | {id, name: .person.firstName}]'

# Count items
intelliflo clients list | jq '.count'
```

### With Python

```python
import subprocess
import json

result = subprocess.run(
    ["intelliflo", "clients", "get", "12345"],
    capture_output=True,
    text=True
)
data = json.loads(result.stdout)
print(data["person"]["firstName"])
```

## Configuration

### Default Format

Set the default format in configuration:

```bash
intelliflo config set default_format json
# or
intelliflo config set default_format table
```

### Priority

Format is determined by (highest to lowest priority):

1. `--format` command-line argument
2. `INTELLIFLO_FORMAT` environment variable
3. `default_format` in configuration
4. Default: `json`
