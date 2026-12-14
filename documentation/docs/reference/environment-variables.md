# Environment Variables

The Intelliflo CLI reads configuration from environment variables. These take precedence over configuration files but are overridden by command-line arguments.

## Reference

| Variable | Description | Example |
|----------|-------------|---------|
| `INTELLIFLO_CLIENT_ID` | OAuth client ID | `abc123` |
| `INTELLIFLO_CLIENT_SECRET` | OAuth client secret | `secret123` |
| `INTELLIFLO_API_KEY` | API key for requests | `key123` |
| `INTELLIFLO_TENANT_ID` | Tenant ID | `12345` |
| `INTELLIFLO_REGION` | API region | `uk` or `us` |
| `INTELLIFLO_PROFILE` | Profile name | `production` |
| `INTELLIFLO_FORMAT` | Output format | `json` or `table` |
| `INTELLIFLO_AUTH_URL` | Custom identity server URL | `https://...` |
| `INTELLIFLO_API_URL` | Custom API base URL | `https://.../v2` |
| `INTELLIFLO_DRY_RUN` | Same as `--dry-run` | `true` |
| `INTELLIFLO_TIMEOUT` | Request timeout in seconds (default 30) | `60` |
| `INTELLIFLO_MAX_RETRIES` | Retries for transient failures (default 3) | `0` |

`INTELLIFLO_CLIENT_ID`, `INTELLIFLO_CLIENT_SECRET` and `INTELLIFLO_API_KEY` together are enough to run commands: no profile or config file is needed. Empty values are treated as unset.

## Authentication Variables

### INTELLIFLO_CLIENT_ID

OAuth client ID for your application.

```bash
export INTELLIFLO_CLIENT_ID="your-client-id"
```

### INTELLIFLO_CLIENT_SECRET

OAuth client secret for your application.

```bash
export INTELLIFLO_CLIENT_SECRET="your-client-secret"
```

!!! warning
    Keep this value secure. Do not commit to version control.

### INTELLIFLO_API_KEY

API key for request authentication.

```bash
export INTELLIFLO_API_KEY="your-api-key"
```

!!! warning
    Keep this value secure. Do not commit to version control.

### INTELLIFLO_TENANT_ID

Tenant ID for multi-tenant access (optional).

```bash
export INTELLIFLO_TENANT_ID="12345"
```

## Configuration Variables

### INTELLIFLO_REGION

API region to use.

```bash
export INTELLIFLO_REGION="uk"  # or "us"
```

| Value | API URL |
|-------|---------|
| `uk` | `https://api.gb.intelliflo.net/v2` |
| `us` | `https://api.us.intelliflo.net/v2` |

### INTELLIFLO_PROFILE

Configuration profile to use.

```bash
export INTELLIFLO_PROFILE="production"
```

When set, credentials and settings are loaded from this profile.

### INTELLIFLO_FORMAT

Default output format.

```bash
export INTELLIFLO_FORMAT="json"  # or "table"
```

### INTELLIFLO_AUTH_URL

Custom authentication URL (advanced usage).

```bash
export INTELLIFLO_AUTH_URL="https://custom-identity.example.com"
```

This overrides the default identity server URL for the region (including `--region`).

### INTELLIFLO_API_URL

Custom API base URL (advanced usage, e.g. a sandbox or a mock server in tests).

```bash
export INTELLIFLO_API_URL="https://api.example.com/v2"
```

This overrides the region's API URL and any `api_url` in the profile.

## Precedence

Configuration is resolved in this order (highest to lowest priority):

1. **Command-line arguments** (`--profile`, `--region`, etc.)
2. **Environment variables** (`INTELLIFLO_*`)
3. **Profile configuration** (from config file)
4. **Default values**

### Example

```bash
# Environment sets region to UK
export INTELLIFLO_REGION=uk

# Command-line overrides to US
intelliflo clients list --region us
# Uses US region
```

## Usage Examples

### CI/CD Environment

```bash
# Set in CI/CD environment
export INTELLIFLO_CLIENT_ID="${INTELLIFLO_CLIENT_ID}"
export INTELLIFLO_CLIENT_SECRET="${INTELLIFLO_CLIENT_SECRET}"
export INTELLIFLO_API_KEY="${INTELLIFLO_API_KEY}"
export INTELLIFLO_REGION="uk"

# Run commands
intelliflo tenants current
intelliflo clients list --top 10
```

### Docker

```bash
docker run \
  -e INTELLIFLO_CLIENT_ID=xxx \
  -e INTELLIFLO_CLIENT_SECRET=xxx \
  -e INTELLIFLO_API_KEY=xxx \
  -e INTELLIFLO_REGION=uk \
  intelliflo-cli clients list
```

### Shell Script

```bash
#!/bin/bash
# Load from secure location
source ~/.intelliflo-credentials

# Run commands
intelliflo clients list
```

### dotenv File

Create a `.env` file:

```bash
INTELLIFLO_CLIENT_ID=your-client-id
INTELLIFLO_CLIENT_SECRET=your-client-secret
INTELLIFLO_API_KEY=your-api-key
INTELLIFLO_REGION=uk
```

Load with:

```bash
export $(cat .env | xargs)
intelliflo tenants current
```

!!! warning
    Never commit `.env` files to version control. Add to `.gitignore`.

## GitHub Actions

```yaml
env:
  INTELLIFLO_CLIENT_ID: ${{ secrets.INTELLIFLO_CLIENT_ID }}
  INTELLIFLO_CLIENT_SECRET: ${{ secrets.INTELLIFLO_CLIENT_SECRET }}
  INTELLIFLO_API_KEY: ${{ secrets.INTELLIFLO_API_KEY }}
  INTELLIFLO_REGION: uk
```

## Debugging

Check which values are being used:

```bash
# Show environment variables (mask secrets)
env | grep INTELLIFLO | sed 's/\(SECRET\|KEY\)=.*/\1=***/'

# Show the resolved profile, credential source and URLs (no secrets)
intelliflo config auth status

# Verbose mode logs requests, retries and responses to stderr (secrets are not logged)
intelliflo tenants current --verbose
```

## Security Best Practices

1. **Never commit secrets** - Use environment variables or secrets managers
2. **Rotate credentials** - Regularly rotate client secrets and API keys
3. **Use least privilege** - Request only necessary scopes
4. **Audit access** - Log and monitor CLI usage in production
5. **Secure CI/CD** - Use secrets management in pipelines
