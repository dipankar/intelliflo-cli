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

Results are printed to **stdout**; logs and errors go to **stderr**, so stdout can always be piped into a JSON parser.

### Single Resource Response

```json
{
  "success": true,
  "data": {
    "id": 12345,
    "person": {
      "firstName": "John",
      "lastName": "Smith"
    }
  }
}
```

### List Response

```json
{
  "success": true,
  "data": [
    { "id": 12345, "person": { "firstName": "John", "lastName": "Smith" } },
    { "id": 12346, "person": { "firstName": "Jane", "lastName": "Doe" } }
  ],
  "count": 2,
  "has_more": true,
  "total_count": 150,
  "next_skip": 2
}
```

| Field | Type | Description |
|-------|------|-------------|
| `data` | Array | Items returned |
| `count` | Integer | Number of items in `data` |
| `has_more` | Boolean | Whether more items exist beyond those returned |
| `total_count` | Integer | Total matching items (only when the API reports it) |
| `next_skip` | Integer | `--skip` value for the next page (only when `has_more` is true and the offset is known) |

See [Pagination & Filtering](../guides/pagination-filtering.md) for `--all` and `--limit`.

### Exists Response

```json
{"success": true, "exists": true}
```

### Success Message Response

```json
{
  "success": true,
  "message": "Client 12345 deleted successfully"
}
```

### Dry-Run Response

With `--dry-run`, mutating commands print the request instead of sending it (exit code 0). Secrets are redacted.

```json
{
  "success": true,
  "data": {
    "dry_run": true,
    "request": {
      "method": "DELETE",
      "url": "https://api.gb.intelliflo.net/v2/clients/12345",
      "headers": {
        "Authorization": "Bearer <redacted>",
        "x-api-key": "<redacted>",
        "Accept": "application/json"
      },
      "body": null
    }
  }
}
```

### Error Response

Errors go to **stderr** as one line of JSON:

```json
{"success":false,"error":{"code":"NOT_FOUND","message":"clients with id 99999999 not found","hint":"Check the ID(s) and that they belong to this tenant","type":"not_found","status":404}}
```

`error.code`, `error.message` and `error.type` are always present; `error.hint` is included when there is a useful next step. See [Exit Codes](exit-codes.md) for all codes and extra fields.

## Table Format

Table format renders results as text tables for terminal use.

```bash
intelliflo clients list --format table

# Via environment
export INTELLIFLO_FORMAT=table
intelliflo clients list
```

Example:

```
 id    | clientType | status
-------+------------+--------
 12345 | Person     | Active
 12346 | Person     | Active
Showing 2 of 150 results (more available: --skip 2)
```

- Lists show the item ID first, then up to 8 top-level fields; array fields are omitted.
- Nested objects with a `name` or `id` show that value; others show compact JSON.
- Cells longer than 40 characters are truncated.
- Single resources are shown as a field/value table.
- The "Showing ..." summary goes to stderr.

Use JSON for anything that parses the output.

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
intelliflo clients get 12345 | jq '.data.person.firstName'

# Filter list
intelliflo clients list | jq '.data[] | select(.status == "Active")'

# Transform output
intelliflo clients list | jq '[.data[] | {id, name: .person.firstName}]'

# Number of items returned
intelliflo clients list | jq '.count'
```

### With Python

```python
import json
import subprocess

result = subprocess.run(
    ["intelliflo", "clients", "get", "12345"],
    capture_output=True,
    text=True,
)
if result.returncode == 0:
    client = json.loads(result.stdout)["data"]
    print(client["person"]["firstName"])
else:
    error = json.loads(result.stderr.strip().splitlines()[-1])["error"]
    print(error["code"], error["message"], error.get("hint"))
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
