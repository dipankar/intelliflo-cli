# Configuration

The Intelliflo CLI uses a profile-based configuration system. This allows you to manage multiple environments, tenants, or credential sets.

## Configuration Files

The CLI stores configuration in two files:

| File | Location | Purpose |
|------|----------|---------|
| `config.toml` | `~/.config/intelliflo/config.toml` | Profiles and settings |
| `credentials.toml` | `~/.config/intelliflo/credentials.toml` | Secrets (client secret, API key) |

!!! note
    On Windows, configuration is stored in `%APPDATA%\intelliflo\`.

## Creating a Profile

Create a profile with your client ID and region:

```bash
intelliflo config profile create production \
  --client-id your-client-id \
  --region uk
```

### Profile Options

| Option | Description | Required |
|--------|-------------|----------|
| `--client-id` | OAuth client ID | Yes |
| `--region` | API region (`uk` or `us`) | Yes (default: `uk`) |
| `--tenant-id` | Tenant ID | No |

## Setting Credentials

After creating a profile, set the credentials:

```bash
intelliflo config auth login \
  --profile production \
  --client-secret your-client-secret \
  --api-key your-api-key
```

!!! warning
    Credentials are stored in `credentials.toml`. Ensure this file has appropriate permissions (600).

## Setting the Default Profile

Set which profile to use by default:

```bash
intelliflo config profile use production
```

## Managing Profiles

### List All Profiles

```bash
intelliflo config profile list
```

Output:
```json
{
  "profiles": [
    {"name": "production", "is_default": true},
    {"name": "staging", "is_default": false}
  ]
}
```

### Delete a Profile

```bash
intelliflo config profile delete staging
```

## Configuration Settings

View current configuration:

```bash
intelliflo config show
```

Set configuration values:

```bash
# Set default profile
intelliflo config set default_profile production

# Set default region
intelliflo config set default_region uk

# Set default output format
intelliflo config set default_format json
```

### Available Settings

| Key | Description | Values |
|-----|-------------|--------|
| `default_profile` | Profile to use when `--profile` not specified | Profile name |
| `default_region` | Default API region | `uk`, `us` |
| `default_format` | Default output format | `json`, `table` |

## Environment Variables

Environment variables override configuration file settings:

| Variable | Description |
|----------|-------------|
| `INTELLIFLO_CLIENT_ID` | OAuth client ID |
| `INTELLIFLO_CLIENT_SECRET` | OAuth client secret |
| `INTELLIFLO_API_KEY` | API key |
| `INTELLIFLO_TENANT_ID` | Tenant ID |
| `INTELLIFLO_REGION` | API region |
| `INTELLIFLO_PROFILE` | Profile name |
| `INTELLIFLO_FORMAT` | Output format |

### Example: Using Environment Variables

```bash
export INTELLIFLO_CLIENT_ID=your-client-id
export INTELLIFLO_CLIENT_SECRET=your-secret
export INTELLIFLO_API_KEY=your-api-key
export INTELLIFLO_REGION=uk

intelliflo tenants current
```

## Authentication Status

Check if credentials are configured correctly:

```bash
intelliflo config auth status
```

Output:
```json
{
  "profile": "production",
  "authenticated": true,
  "region": "uk",
  "api_url": "https://api.gb.intelliflo.net/v2"
}
```

## Logout

Clear credentials for a profile:

```bash
intelliflo config auth logout --profile production
```

## Configuration Precedence

Settings are resolved in this order (highest to lowest priority):

1. Command-line arguments (`--profile`, `--region`, `--format`)
2. Environment variables (`INTELLIFLO_*`)
3. Configuration file defaults

## Example: Multiple Environments

```bash
# Create profiles for different environments
intelliflo config profile create production --client-id prod-client --region uk
intelliflo config profile create staging --client-id staging-client --region uk
intelliflo config profile create us-production --client-id us-client --region us

# Set credentials for each
intelliflo config auth login --profile production --client-secret xxx --api-key yyy
intelliflo config auth login --profile staging --client-secret xxx --api-key yyy
intelliflo config auth login --profile us-production --client-secret xxx --api-key yyy

# Use a specific profile
intelliflo clients list --profile staging

# Or set default
intelliflo config profile use production
```

## Next Steps

With configuration complete, proceed to [Quick Start](quickstart.md) to run your first commands.
