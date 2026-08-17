# clients

Manage CRM clients and their sub-resources.

## Synopsis

```bash
intelliflo clients <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List clients with optional filtering |
| `get` | Get a client by ID |
| `exists` | Check if a client exists |
| `create` | Create a new client |
| `update` | Update a client |
| `delete` | Delete a client |
| `segments` | List client segments |
| `addresses` | Manage client addresses |
| `contacts` | Manage client contact details |
| `dependants` | Manage client dependants |
| `employments` | Manage client employments |
| `incomes` | Manage client incomes |
| `expenditures` | Manage client expenditures |
| `vulnerabilities` | Manage client vulnerabilities |
| `marketing-preferences` | Manage marketing preferences |
| `relationships` | Manage client relationships |

## List Clients

```bash
intelliflo clients list [OPTIONS]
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
# List first 10 clients
intelliflo clients list --top 10

# Filter by name
intelliflo clients list --filter "person.firstName eq 'John'"

# Filter by segment
intelliflo clients list --filter "segment eq 'Gold'"

# Paginate through results
intelliflo clients list --top 25 --skip 50

# Sort by creation date
intelliflo clients list --order-by "createdAt desc"

# Complex filter
intelliflo clients list --filter "person.lastName eq 'Smith' and status eq 'Active'"
```

## Get Client

```bash
intelliflo clients get <ID>
```

### Example

```bash
intelliflo clients get 12345
```

Output:
```json
{
  "id": 12345,
  "person": {
    "title": "Mr",
    "firstName": "John",
    "lastName": "Smith",
    "dateOfBirth": "1980-01-15"
  },
  "segment": "Gold",
  "status": "Active"
}
```

## Check Client Exists

```bash
intelliflo clients exists <ID>
```

### Example

```bash
intelliflo clients exists 12345
```

Output:
```json
{"exists": true}
```

## Create Client

```bash
intelliflo clients create [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Examples

```bash
# Inline JSON
intelliflo clients create --data '{
  "person": {
    "title": "Mr",
    "firstName": "John",
    "lastName": "Smith"
  }
}'

# From file
intelliflo clients create --file client.json

# From stdin
cat client.json | intelliflo clients create --stdin
```

## Update Client

```bash
intelliflo clients update <ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |
| `--patch` | Use PATCH instead of PUT |

### Examples

```bash
# Full update
intelliflo clients update 12345 --file client.json

# Partial update
intelliflo clients update 12345 --patch --data '{"segment": "Platinum"}'
```

## Delete Client

```bash
intelliflo clients delete <ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### Example

```bash
intelliflo clients delete 12345 --force
```

## List Segments

```bash
intelliflo clients segments
```

Lists all available client segments.

## Sub-Resources

### Addresses

```bash
# List addresses
intelliflo clients addresses list <CLIENT_ID>

# Get address
intelliflo clients addresses get <CLIENT_ID> <ADDRESS_ID>

# Create address
intelliflo clients addresses create <CLIENT_ID> --data '{
  "addressType": "Home",
  "line1": "123 Main Street",
  "city": "London",
  "postcode": "SW1A 1AA"
}'

# Update address
intelliflo clients addresses update <CLIENT_ID> <ADDRESS_ID> --data '{...}'

# Delete address
intelliflo clients addresses delete <CLIENT_ID> <ADDRESS_ID>
```

### Contacts

```bash
# List contacts
intelliflo clients contacts list <CLIENT_ID>

# Create contact
intelliflo clients contacts create <CLIENT_ID> --data '{
  "contactType": "Email",
  "value": "john@example.com"
}'
```

### Dependants

```bash
# List dependants
intelliflo clients dependants list <CLIENT_ID>

# Create dependant
intelliflo clients dependants create <CLIENT_ID> --data '{
  "firstName": "Jane",
  "lastName": "Smith",
  "relationship": "Child"
}'
```

### Employments

```bash
# List employments
intelliflo clients employments list <CLIENT_ID>

# Create employment
intelliflo clients employments create <CLIENT_ID> --data '{
  "employer": "Acme Corp",
  "jobTitle": "Manager",
  "status": "Employed"
}'
```

### Incomes

```bash
# List incomes
intelliflo clients incomes list <CLIENT_ID>

# Create income
intelliflo clients incomes create <CLIENT_ID> --data '{
  "incomeType": "Salary",
  "amount": {"value": 50000, "currency": "GBP"},
  "frequency": "Annual"
}'
```

### Expenditures

```bash
# List expenditures
intelliflo clients expenditures list <CLIENT_ID>

# Create expenditure
intelliflo clients expenditures create <CLIENT_ID> --data '{
  "expenditureType": "Mortgage",
  "amount": {"value": 1500, "currency": "GBP"},
  "frequency": "Monthly"
}'
```

### Vulnerabilities

```bash
# List vulnerabilities
intelliflo clients vulnerabilities list <CLIENT_ID>
```

### Marketing Preferences

```bash
# List marketing preferences
intelliflo clients marketing-preferences list <CLIENT_ID>
```

### Relationships

```bash
# List relationships
intelliflo clients relationships list <CLIENT_ID>

# Create relationship
intelliflo clients relationships create <CLIENT_ID> --data '{
  "relatedClientId": 67890,
  "relationshipType": "Spouse"
}'
```
