# plans

Manage financial plans and their sub-resources.

## Synopsis

```bash
intelliflo plans <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List plans for a client |
| `get` | Get a plan by ID |
| `exists` | Check if a plan exists |
| `create` | Create a new plan |
| `update` | Update a plan |
| `delete` | Delete a plan |
| `holdings` | List plan holdings |
| `contributions` | List plan contributions |
| `withdrawals` | List plan withdrawals |
| `valuations` | List plan valuations |
| `beneficiaries` | List plan beneficiaries |
| `charges` | List plan charges |
| `transactions` | List plan transactions |
| `fees` | List plan fees |

## List Plans

```bash
intelliflo plans list <CLIENT_ID> [OPTIONS]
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
# List plans for client 12345
intelliflo plans list 12345

# Filter by plan type
intelliflo plans list 12345 --filter "planType eq 'ISA'"
```

## Get Plan

```bash
intelliflo plans get <CLIENT_ID> <PLAN_ID>
```

### Example

```bash
intelliflo plans get 12345 67890
```

## Check Plan Exists

```bash
intelliflo plans exists <CLIENT_ID> <PLAN_ID>
```

### Example

```bash
intelliflo plans exists 12345 67890
```

## Create Plan

```bash
intelliflo plans create <CLIENT_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo plans create 12345 --data '{
  "planType": "ISA",
  "provider": {"id": 100},
  "status": "Active"
}'
```

## Update Plan

```bash
intelliflo plans update <CLIENT_ID> <PLAN_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |
| `--patch` | Use PATCH instead of PUT |

### Example

```bash
intelliflo plans update 12345 67890 --patch --data '{"status": "Closed"}'
```

## Delete Plan

```bash
intelliflo plans delete <CLIENT_ID> <PLAN_ID> [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--force` | Skip confirmation prompt |

### Example

```bash
intelliflo plans delete 12345 67890 --force
```

## Plan Holdings

```bash
intelliflo plans holdings <CLIENT_ID> <PLAN_ID>
```

Lists all fund holdings within a plan.

### Example

```bash
intelliflo plans holdings 12345 67890
```

## Plan Contributions

```bash
intelliflo plans contributions <CLIENT_ID> <PLAN_ID>
```

Lists all contributions to a plan.

### Example

```bash
intelliflo plans contributions 12345 67890
```

## Plan Withdrawals

```bash
intelliflo plans withdrawals <CLIENT_ID> <PLAN_ID>
```

Lists all withdrawals from a plan.

### Example

```bash
intelliflo plans withdrawals 12345 67890
```

## Plan Valuations

```bash
intelliflo plans valuations <CLIENT_ID> <PLAN_ID>
```

Lists plan valuation history.

### Example

```bash
intelliflo plans valuations 12345 67890
```

## Plan Beneficiaries

```bash
intelliflo plans beneficiaries <CLIENT_ID> <PLAN_ID>
```

Lists plan beneficiaries.

### Example

```bash
intelliflo plans beneficiaries 12345 67890
```

## Plan Charges

```bash
intelliflo plans charges <CLIENT_ID> <PLAN_ID>
```

Lists plan charges.

### Example

```bash
intelliflo plans charges 12345 67890
```

## Plan Transactions

```bash
intelliflo plans transactions <CLIENT_ID> <PLAN_ID>
```

Lists plan transactions.

### Example

```bash
intelliflo plans transactions 12345 67890
```

## Plan Fees

```bash
intelliflo plans fees <CLIENT_ID> <PLAN_ID>
```

Lists fees linked to a plan.

### Example

```bash
intelliflo plans fees 12345 67890
```
