# webhooks

Manage webhook subscriptions.

## Synopsis

```bash
intelliflo webhooks <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `list` | List webhook subscriptions |
| `get` | Get a webhook subscription |
| `create` | Create a webhook subscription |
| `delete` | Delete a webhook subscription |

## List Webhooks

```bash
intelliflo webhooks list
```

Lists all webhook subscriptions for your tenant.

### Example

```bash
intelliflo webhooks list
```

Output:
```json
{
  "items": [
    {
      "id": 12345,
      "url": "https://example.com/webhook",
      "events": ["client.created", "client.updated"],
      "active": true
    }
  ]
}
```

## Get Webhook

```bash
intelliflo webhooks get <ID>
```

### Example

```bash
intelliflo webhooks get 12345
```

## Create Webhook

```bash
intelliflo webhooks create [OPTIONS]
```

### Options

| Option | Description |
|--------|-------------|
| `--data <JSON>` | Inline JSON data |
| `--file <PATH>` | Read data from file |
| `--stdin` | Read data from stdin |

### Example

```bash
intelliflo webhooks create --data '{
  "url": "https://example.com/webhook",
  "events": ["client.created", "client.updated", "client.deleted"]
}'
```

### Available Events

| Event | Description |
|-------|-------------|
| `client.created` | Client created |
| `client.updated` | Client updated |
| `client.deleted` | Client deleted |
| `lead.created` | Lead created |
| `lead.updated` | Lead updated |
| `plan.created` | Plan created |
| `plan.updated` | Plan updated |
| `opportunity.created` | Opportunity created |
| `opportunity.updated` | Opportunity updated |
| `servicecase.created` | Service case created |
| `servicecase.updated` | Service case updated |

## Delete Webhook

```bash
intelliflo webhooks delete <ID>
```

### Example

```bash
intelliflo webhooks delete 12345
```

## Webhook Payload

Webhook payloads are sent as JSON:

```json
{
  "event": "client.created",
  "timestamp": "2024-01-15T10:30:00Z",
  "data": {
    "id": 12345,
    "person": {
      "firstName": "John",
      "lastName": "Smith"
    }
  }
}
```

## Security

Webhooks include a signature header for verification:

| Header | Description |
|--------|-------------|
| `X-Intelliflo-Signature` | HMAC-SHA256 signature of the payload |

Verify webhooks by computing the HMAC-SHA256 of the request body using your webhook secret.
