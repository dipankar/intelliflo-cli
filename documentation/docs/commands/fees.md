# fees

Manage client and plan fees.

## Synopsis

```bash
intelliflo fees <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list-client` | List fees for a client |
| `get-client` | Get a client fee |
| `create-client` | Create a fee for a client |
| `update-client` | Update a client fee |
| `list-plan` | List fees for a plan |
| `link-plan` | Link a fee to a plan |
| `unlink-plan` | Unlink a fee from a plan |

## List Client Fees

```bash
intelliflo fees list-client <CLIENT_ID> [OPTIONS]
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
intelliflo fees list-client 12345

# Filter by fee type
intelliflo fees list-client 12345 --filter "feeType eq 'Ongoing'"
```

## Get Client Fee

```bash
intelliflo fees get-client <CLIENT_ID> <FEE_ID>
```

### Example

```bash
intelliflo fees get-client 12345 67890
```

## Create Client Fee

```bash
intelliflo fees create-client <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo fees create-client 12345 --data '{
  "feeType": "Ongoing",
  "amount": {"value": 500, "currency": "GBP"},
  "frequency": "Annual",
  "description": "Annual advisory fee"
}'
```

## Update Client Fee

```bash
intelliflo fees update-client <CLIENT_ID> <FEE_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo fees update-client 12345 67890 --data '{
  "amount": {"value": 600, "currency": "GBP"}
}'
```

## List Plan Fees

```bash
intelliflo fees list-plan <CLIENT_ID> <PLAN_ID>
```

Lists all fees linked to a plan.

### Example

```bash
intelliflo fees list-plan 12345 67890
```

## Link Fee to Plan

```bash
intelliflo fees link-plan <CLIENT_ID> <PLAN_ID> <FEE_ID>
```

Links an existing client fee to a plan.

### Example

```bash
intelliflo fees link-plan 12345 67890 11111
```

## Unlink Fee from Plan

```bash
intelliflo fees unlink-plan <CLIENT_ID> <PLAN_ID> <FEE_ID>
```

Unlinks a fee from a plan.

### Example

```bash
intelliflo fees unlink-plan 12345 67890 11111
```
