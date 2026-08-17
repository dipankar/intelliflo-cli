# Authentication

The Intelliflo CLI uses OAuth2 Client Credentials flow for authentication. This guide explains how authentication works and how to troubleshoot issues.

## Overview

The CLI authenticates using three credentials:

| Credential | Description |
|------------|-------------|
| Client ID | Identifies your application |
| Client Secret | Secret key for your application |
| API Key | Additional authentication layer |

These credentials are obtained from the Intelliflo Platform developer portal.

## OAuth2 Client Credentials Flow

```
┌─────────┐                              ┌─────────────────┐
│   CLI   │                              │ Identity Server │
└────┬────┘                              └────────┬────────┘
     │                                            │
     │  1. POST /connect/token                    │
     │     - client_id                            │
     │     - client_secret                        │
     │     - grant_type=client_credentials        │
     │ ─────────────────────────────────────────► │
     │                                            │
     │  2. Access Token Response                  │
     │     - access_token                         │
     │     - expires_in                           │
     │ ◄───────────────────────────────────────── │
     │                                            │
┌────┴────┐                              ┌────────┴────────┐
│   CLI   │                              │    API Server   │
└────┬────┘                              └────────┬────────┘
     │                                            │
     │  3. API Request                            │
     │     - Authorization: Bearer <token>        │
     │     - x-api-key: <api_key>                 │
     │ ─────────────────────────────────────────► │
     │                                            │
     │  4. API Response                           │
     │ ◄───────────────────────────────────────── │
```

## Token Management

The CLI automatically manages tokens:

1. **Caching**: Tokens are cached in memory for the duration of the CLI session
2. **Refresh**: Tokens are automatically refreshed before they expire
3. **Retry**: If a request fails with 401, the token is refreshed and the request is retried

## Setting Up Authentication

### Step 1: Create a Profile

```bash
intelliflo config profile create production \
  --client-id your-client-id \
  --region uk
```

### Step 2: Set Credentials

```bash
intelliflo config auth login \
  --profile production \
  --client-secret your-client-secret \
  --api-key your-api-key
```

### Step 3: Verify

```bash
intelliflo config auth status --profile production
```

Expected output:
```json
{
  "profile": "production",
  "authenticated": true,
  "region": "uk",
  "api_url": "https://api.gb.intelliflo.net/v2"
}
```

## Environment Variables

You can also authenticate using environment variables:

```bash
export INTELLIFLO_CLIENT_ID=your-client-id
export INTELLIFLO_CLIENT_SECRET=your-client-secret
export INTELLIFLO_API_KEY=your-api-key
export INTELLIFLO_REGION=uk

intelliflo tenants current
```

### Precedence

1. Command-line arguments
2. Environment variables
3. Profile configuration

## Multi-Tenant Access

If you have access to multiple tenants, specify the tenant ID:

```bash
# In profile
intelliflo config profile create tenant1 \
  --client-id your-client-id \
  --region uk \
  --tenant-id 12345

# Or via environment
export INTELLIFLO_TENANT_ID=12345
```

## Troubleshooting

### Invalid Credentials

```json
{
  "type": "oauth_error",
  "message": "Token request failed with status 401: invalid_client",
  "code": "OAUTH_ERROR"
}
```

**Solution**: Verify your client ID and client secret are correct.

### Missing API Key

```json
{
  "type": "api_error",
  "message": "API key required",
  "code": "UNAUTHORIZED",
  "status": 401
}
```

**Solution**: Ensure you've set the API key with `intelliflo config auth login`.

### Token Expired

The CLI automatically handles token refresh. If you see persistent token expiration errors:

1. Check your system clock is synchronized
2. Clear credentials and re-authenticate:

```bash
intelliflo config auth logout --profile production
intelliflo config auth login \
  --profile production \
  --client-secret your-secret \
  --api-key your-api-key
```

### Region Mismatch

```json
{
  "type": "api_error",
  "message": "Not found",
  "code": "NOT_FOUND",
  "status": 404
}
```

**Solution**: Ensure you're using the correct region for your credentials. UK credentials won't work on US region and vice versa.

```bash
# Check your profile region
intelliflo config show | jq '.profiles'

# Update if needed
intelliflo config profile create production \
  --client-id your-client-id \
  --region us  # or uk
```

### Network Issues

```json
{
  "type": "oauth_error",
  "message": "Token request failed: connection refused",
  "code": "OAUTH_ERROR"
}
```

**Solution**: Check your network connection and firewall settings. The CLI needs to reach:

- `https://identity.gb.intelliflo.net` (UK)
- `https://identity.us.intelliflo.net` (US)

## Security Best Practices

### Protect Credentials

1. Never commit credentials to version control
2. Use environment variables in CI/CD
3. Rotate credentials regularly

### File Permissions

The CLI stores credentials in `~/.config/intelliflo/credentials.toml`. Ensure proper permissions:

```bash
chmod 600 ~/.config/intelliflo/credentials.toml
```

### CI/CD Integration

Use environment variables in CI/CD pipelines:

```yaml
# GitHub Actions example
env:
  INTELLIFLO_CLIENT_ID: ${{ secrets.INTELLIFLO_CLIENT_ID }}
  INTELLIFLO_CLIENT_SECRET: ${{ secrets.INTELLIFLO_CLIENT_SECRET }}
  INTELLIFLO_API_KEY: ${{ secrets.INTELLIFLO_API_KEY }}
```

## Identity Server URLs

| Region | Identity Server |
|--------|-----------------|
| UK | `https://identity.gb.intelliflo.net` |
| US | `https://identity.us.intelliflo.net` |

## Token Lifetime

- Access tokens typically expire after 1 hour
- The CLI caches tokens and refreshes them automatically
- No manual token management is required
