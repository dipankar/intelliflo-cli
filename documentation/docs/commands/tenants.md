# tenants

View tenant information.

## Synopsis

```bash
intelliflo tenants <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `current` | Get the current tenant |
| `get` | Get a tenant by ID |

## Get Current Tenant

```bash
intelliflo tenants current
```

Returns information about the tenant associated with your credentials.

### Example

```bash
intelliflo tenants current
```

Output:
```json
{
  "id": 12345,
  "name": "Your Company Ltd",
  "status": "Active",
  "region": "uk"
}
```

This is useful for:

- Verifying your credentials are working
- Confirming which tenant you're connected to
- Checking tenant status

## Get Tenant by ID

```bash
intelliflo tenants get <ID>
```

### Example

```bash
intelliflo tenants get 12345
```

## Common Use Cases

### Verify Authentication

Use `tenants current` as a quick way to verify your credentials:

```bash
if intelliflo tenants current > /dev/null 2>&1; then
  echo "Authentication successful"
else
  echo "Authentication failed"
fi
```

### Check Tenant in Scripts

```bash
TENANT_ID=$(intelliflo tenants current | jq -r '.data.id')
echo "Connected to tenant: $TENANT_ID"
```
