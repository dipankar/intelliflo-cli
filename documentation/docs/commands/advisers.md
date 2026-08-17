# advisers

View adviser information.

## Synopsis

```bash
intelliflo advisers <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List advisers with optional filtering |
| `get` | Get an adviser by ID |
| `exists` | Check if an adviser exists |

!!! note
    The advisers resource is read-only. Advisers are managed through the Intelliflo Platform.

## List Advisers

```bash
intelliflo advisers list [OPTIONS]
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
# List all advisers
intelliflo advisers list

# Filter by status
intelliflo advisers list --filter "status eq 'Active'"

# Filter by name
intelliflo advisers list --filter "contains(name, 'John')"
```

## Get Adviser

```bash
intelliflo advisers get <ID>
```

### Example

```bash
intelliflo advisers get 12345
```

Output:
```json
{
  "id": 12345,
  "name": "John Smith",
  "email": "john.smith@company.com",
  "status": "Active"
}
```

## Check Adviser Exists

```bash
intelliflo advisers exists <ID>
```

### Example

```bash
intelliflo advisers exists 12345
```

Output:
```json
{"exists": true}
```
