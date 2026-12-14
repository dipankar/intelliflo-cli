# Pagination & Filtering

The Intelliflo CLI supports OData query parameters for filtering, sorting, and paginating results.

## Pagination

### Basic Pagination

```bash
# Get first 25 items (default)
intelliflo clients list

# Get first 10 items
intelliflo clients list --top 10

# Skip first 25 items
intelliflo clients list --skip 25

# Get items 26-50
intelliflo clients list --top 25 --skip 25
```

`--top` must be between 1 and 100.

### Fetching Several Pages

```bash
# Every page (requests of --top items until the last page)
intelliflo clients list --all --top 100

# At most 250 items, fetched in pages of 100
intelliflo clients list --limit 250 --top 100

# Combine with filters and a starting offset
intelliflo clients list --filter "status eq 'Active'" --skip 100 --all
```

`--all` and `--limit` request pages at increasing `$skip` offsets and stop on a short or empty page, when the total reported by the API is reached, or when the limit is reached. The combined items are printed as one list. `--all` and `--limit` cannot be used together.

### Response Format

```json
{
  "success": true,
  "data": [...],
  "count": 25,
  "has_more": true,
  "total_count": 150,
  "next_skip": 25
}
```

| Field | Description |
|-------|-------------|
| `data` | Array of results |
| `count` | Number of items in `data` |
| `has_more` | Whether more items exist |
| `total_count` | Total matching items (only when the API reports it) |
| `next_skip` | `--skip` for the next page (only when `has_more` is true) |

### Manual Pagination Example

```bash
#!/bin/bash
# Paginate through all clients one page at a time

skip=0
while true; do
  result=$(intelliflo clients list --top 100 --skip "$skip") || exit $?
  echo "$result" | jq -r '.data[].id'

  [ "$(echo "$result" | jq '.has_more')" = "true" ] || break
  skip=$(echo "$result" | jq '.next_skip')
done
```

## Filtering

Use OData filter expressions with the `--filter` option.

### Operators

| Operator | Description | Example |
|----------|-------------|---------|
| `eq` | Equals | `status eq 'Active'` |
| `ne` | Not equals | `status ne 'Closed'` |
| `gt` | Greater than | `id gt 100` |
| `ge` | Greater than or equal | `id ge 100` |
| `lt` | Less than | `id lt 100` |
| `le` | Less than or equal | `id le 100` |
| `and` | Logical AND | `status eq 'Active' and segment eq 'Gold'` |
| `or` | Logical OR | `segment eq 'Gold' or segment eq 'Platinum'` |
| `not` | Logical NOT | `not (status eq 'Closed')` |

### Functions

| Function | Description | Example |
|----------|-------------|---------|
| `contains` | String contains | `contains(name, 'John')` |
| `startswith` | String starts with | `startswith(name, 'Jo')` |
| `endswith` | String ends with | `endswith(email, '@gmail.com')` |

### Examples

```bash
# Exact match
intelliflo clients list --filter "person.firstName eq 'John'"

# String contains
intelliflo clients list --filter "contains(person.lastName, 'Smith')"

# Combine conditions
intelliflo clients list --filter "person.firstName eq 'John' and segment eq 'Gold'"

# OR condition
intelliflo clients list --filter "segment eq 'Gold' or segment eq 'Platinum'"

# Nested properties
intelliflo clients list --filter "person.dateOfBirth lt '1980-01-01'"

# Date filtering
intelliflo clients list --filter "createdAt gt '2024-01-01T00:00:00Z'"
```

### Filtering Nested Properties

Access nested properties using dot notation:

```bash
# Filter by person's first name
intelliflo clients list --filter "person.firstName eq 'John'"

# Filter by address city
intelliflo clients list --filter "addresses/any(a: a.city eq 'London')"
```

## Sorting

Use the `--order-by` option to sort results.

### Syntax

```bash
intelliflo <command> list --order-by "<field> <direction>"
```

| Direction | Description |
|-----------|-------------|
| `asc` | Ascending (A-Z, 0-9, oldest first) |
| `desc` | Descending (Z-A, 9-0, newest first) |

### Examples

```bash
# Sort by name ascending
intelliflo clients list --order-by "person.lastName asc"

# Sort by creation date descending (newest first)
intelliflo clients list --order-by "createdAt desc"

# Multiple fields (first field takes precedence)
intelliflo clients list --order-by "segment asc, person.lastName asc"
```

## Combining Options

Combine pagination, filtering, and sorting:

```bash
intelliflo clients list \
  --filter "segment eq 'Gold'" \
  --order-by "createdAt desc" \
  --top 10 \
  --skip 0
```

## Common Patterns

### Get All Gold Clients

```bash
intelliflo clients list --filter "segment eq 'Gold'" --top 100
```

### Find Clients by Email Domain

```bash
intelliflo clients list --filter "contains(email, '@company.com')"
```

### Get Recent Clients

```bash
intelliflo clients list \
  --filter "createdAt gt '2024-01-01'" \
  --order-by "createdAt desc"
```

### Find Active Plans

```bash
intelliflo plans list 12345 --filter "status eq 'Active'"
```

### Search Across Fields

```bash
# Use multiple contains with OR
intelliflo clients list \
  --filter "contains(person.firstName, 'John') or contains(person.lastName, 'John')"
```

## Limits

| Parameter | Limit |
|-----------|-------|
| `--top` | Maximum 100 per request |
| Filter complexity | Depends on API |

## Using with jq

Combine CLI output with jq for additional filtering:

```bash
# Get client IDs only
intelliflo clients list | jq '.data[].id'

# Count results
intelliflo clients list | jq '.count'

# Filter in jq (for complex conditions)
intelliflo clients list | jq '.data[] | select(.segment == "Gold")'

# Transform output
intelliflo clients list | jq '[.data[] | {id, name: .person.firstName}]'
```

## Troubleshooting

### Invalid Filter Syntax

```json
{"success":false,"error":{"code":"BAD_REQUEST","message":"Invalid filter expression","type":"api_error","status":400}}
```

**Solution**: Check your filter syntax. Common issues:

- Missing quotes around string values
- Incorrect property names (check API documentation)
- Unsupported operators

### No Results

If your filter returns no results:

1. Remove filters to verify data exists
2. Check property names are correct
3. Verify filter values match exactly (case-sensitive)

```bash
# Debug: list without filter first
intelliflo clients list --top 5
```
