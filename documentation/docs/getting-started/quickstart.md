# Quick Start

This guide walks you through common operations with the Intelliflo CLI.

## Prerequisites

Before starting, ensure you have:

1. [Installed](installation.md) the CLI
2. [Configured](configuration.md) a profile with credentials

## Verify Authentication

First, verify your credentials are working:

```bash
intelliflo tenants current
```

You should see your tenant information:

```json
{
  "id": 12345,
  "name": "Your Company Ltd",
  "status": "Active"
}
```

## Working with Clients

### List Clients

```bash
# List first 25 clients (default)
intelliflo clients list

# List with specific count
intelliflo clients list --top 10

# Paginate through results
intelliflo clients list --top 25 --skip 25
```

### Filter Clients

Use OData filter expressions:

```bash
# Filter by first name
intelliflo clients list --filter "person.firstName eq 'John'"

# Filter by segment
intelliflo clients list --filter "segment eq 'Gold'"

# Complex filters
intelliflo clients list --filter "person.lastName eq 'Smith' and status eq 'Active'"
```

### Sort Results

```bash
# Sort by creation date (newest first)
intelliflo clients list --order-by "createdAt desc"

# Sort by name
intelliflo clients list --order-by "person.lastName asc"
```

### Get a Specific Client

```bash
intelliflo clients get 12345
```

### Check if Client Exists

```bash
intelliflo clients exists 12345
```

Returns:
```json
{"exists": true}
```

### Create a Client

From inline JSON:

```bash
intelliflo clients create --data '{
  "person": {
    "title": "Mr",
    "firstName": "John",
    "lastName": "Smith",
    "dateOfBirth": "1980-01-15"
  },
  "segment": "Standard"
}'
```

From a file:

```bash
intelliflo clients create --file client.json
```

From stdin:

```bash
cat client.json | intelliflo clients create --stdin
```

### Update a Client

Full update (PUT):

```bash
intelliflo clients update 12345 --file client.json
```

Partial update (PATCH):

```bash
intelliflo clients update 12345 --patch --data '{"segment": "Gold"}'
```

### Delete a Client

```bash
# With confirmation prompt
intelliflo clients delete 12345

# Skip confirmation
intelliflo clients delete 12345 --force
```

## Working with Client Sub-Resources

Clients have several sub-resources (addresses, contacts, etc.):

### List Addresses

```bash
intelliflo clients addresses list 12345
```

### Add an Address

```bash
intelliflo clients addresses create 12345 --data '{
  "addressType": "Home",
  "line1": "123 Main Street",
  "city": "London",
  "postcode": "SW1A 1AA"
}'
```

### Other Sub-Resources

```bash
# Contacts
intelliflo clients contacts list 12345

# Dependants
intelliflo clients dependants list 12345

# Employments
intelliflo clients employments list 12345

# Incomes
intelliflo clients incomes list 12345

# Expenditures
intelliflo clients expenditures list 12345
```

## Working with Plans

### List Plans for a Client

```bash
intelliflo plans list 12345
```

### Get Plan Details

```bash
intelliflo plans get 12345 67890
```

### View Plan Holdings

```bash
intelliflo plans holdings 12345 67890
```

### View Plan Valuations

```bash
intelliflo plans valuations 12345 67890
```

## Output Formats

### JSON (Default)

```bash
intelliflo clients get 12345 --format json
```

### Table

```bash
intelliflo clients list --format table
```

Output:
```
+-------+------------+-----------+----------+
| ID    | First Name | Last Name | Segment  |
+-------+------------+-----------+----------+
| 12345 | John       | Smith     | Gold     |
| 12346 | Jane       | Doe       | Standard |
+-------+------------+-----------+----------+
```

## Using Different Regions

Switch between UK and US regions:

```bash
# UK region (default)
intelliflo clients list --region uk

# US region
intelliflo clients list --region us
```

## Using Different Profiles

Override the default profile:

```bash
intelliflo clients list --profile staging
```

## Piping with jq

The JSON output works well with `jq`:

```bash
# Get client names
intelliflo clients list | jq '.data[].person.firstName'

# Count clients
intelliflo clients list | jq '.count'

# Filter in jq
intelliflo clients list | jq '.data[] | select(.segment == "Gold")'
```

## Error Handling

Errors are returned as structured JSON:

```bash
intelliflo clients get 99999999
```

Output:
```json
{"success":false,"error":{"code":"NOT_FOUND","message":"clients with id 99999999 not found","hint":"Check the ID(s) and that they belong to this tenant","type":"not_found","status":404}}
```

Check exit codes in scripts:

```bash
if intelliflo clients exists 12345; then
  echo "Client exists"
else
  echo "Client not found"
fi
```

## Verbose Output

Enable debug logging:

```bash
intelliflo clients list --verbose
```

Or with environment variable:

```bash
RUST_LOG=debug intelliflo clients list
```

## Next Steps

- Explore the [Command Reference](../commands/index.md) for all available commands
- Learn about [Pagination & Filtering](../guides/pagination-filtering.md)
- Set up [AI Agent Integration](../guides/ai-agent-integration.md)
