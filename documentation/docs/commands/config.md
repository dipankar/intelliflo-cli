# config

Manage CLI configuration, profiles, and authentication.

## Synopsis

```bash
intelliflo config <COMMAND>
```

## Commands

| Command | Description |
|---------|-------------|
| `show` | Show current configuration |
| `set` | Set a configuration value |
| `profile` | Manage profiles |
| `auth` | Authentication commands |

## Show Configuration

```bash
intelliflo config show
```

Displays the current configuration.

### Example

```bash
intelliflo config show
```

Output:
```json
{
  "default_profile": "production",
  "default_region": "uk",
  "default_format": "json",
  "profiles": ["production", "staging"],
  "config_path": "/home/user/.config/intelliflo/config.toml",
  "credentials_path": "/home/user/.config/intelliflo/credentials.toml"
}
```

## Set Configuration

```bash
intelliflo config set <KEY> <VALUE>
```

### Available Keys

| Key | Description | Values |
|-----|-------------|--------|
| `default_profile` | Default profile to use | Profile name |
| `default_region` | Default API region | `uk`, `us` |
| `default_format` | Default output format | `json`, `table` |

### Examples

```bash
# Set default profile
intelliflo config set default_profile production

# Set default region
intelliflo config set default_region uk

# Set default format
intelliflo config set default_format json
```

## Profile Management

### List Profiles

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

### Create Profile

```bash
intelliflo config profile create <NAME> [OPTIONS]
```

#### Options

| Option | Description | Required |
|--------|-------------|----------|
| `--client-id <ID>` | OAuth client ID | Yes |
| `--region <REGION>` | API region (`uk` or `us`) | No (default: `uk`) |
| `--tenant-id <ID>` | Tenant ID | No |

#### Example

```bash
intelliflo config profile create production \
  --client-id your-client-id \
  --region uk \
  --tenant-id your-tenant-id
```

### Delete Profile

```bash
intelliflo config profile delete <NAME>
```

#### Example

```bash
intelliflo config profile delete staging
```

### Set Default Profile

```bash
intelliflo config profile use <NAME>
```

#### Example

```bash
intelliflo config profile use production
```

## Authentication

### Login

```bash
intelliflo config auth login [OPTIONS]
```

Sets credentials for a profile.

#### Options

| Option | Description | Required |
|--------|-------------|----------|
| `--profile <NAME>` | Profile name | No (uses default) |
| `--client-secret <SECRET>` | OAuth client secret | Yes |
| `--api-key <KEY>` | API key | Yes |

#### Example

```bash
intelliflo config auth login \
  --profile production \
  --client-secret your-secret \
  --api-key your-api-key
```

### Logout

```bash
intelliflo config auth logout [OPTIONS]
```

Clears credentials for a profile.

#### Options

| Option | Description |
|--------|-------------|
| `--profile <NAME>` | Profile name (uses default if not specified) |

#### Example

```bash
intelliflo config auth logout --profile staging
```

### Check Status

```bash
intelliflo config auth status [OPTIONS]
```

Shows whether credentials are configured (from `INTELLIFLO_*` environment variables, a profile, or both) and which URLs will be used. Secrets are never printed. With `--check` it also requests an access token, so it verifies the credentials against the identity server.

#### Options

| Option | Description |
|--------|-------------|
| `--profile <NAME>` | Profile name (uses default if not specified) |
| `--check` | Request a token to verify the credentials (network call; fails with exit code 3 if rejected) |

#### Example

```bash
intelliflo config auth status --check
```

Output (configured):
```json
{
  "success": true,
  "data": {
    "profile": "production",
    "configured": true,
    "authenticated": true,
    "credential_source": "profile",
    "client_id": "your-client-id",
    "tenant_id": null,
    "region": "uk",
    "api_url": "https://api.gb.intelliflo.net/v2",
    "auth_url": "https://identity.gb.intelliflo.net",
    "token_check": "ok"
  }
}
```

`authenticated` means credentials are present; `token_check` is `"ok"` only when `--check` succeeded (otherwise `"skipped"`).

Output (not configured, without `--check`; exit code 0):
```json
{
  "success": true,
  "data": {
    "profile": null,
    "configured": false,
    "authenticated": false,
    "error": {"code": "AUTH_NOT_CONFIGURED", "message": "No profile specified and no default profile configured", "hint": "...", "type": "configuration_error"}
  }
}
```

## Configuration Files

The CLI stores configuration in two files:

| File | Location | Purpose |
|------|----------|---------|
| `config.toml` | `~/.config/intelliflo/config.toml` | Profiles and settings |
| `credentials.toml` | `~/.config/intelliflo/credentials.toml` | Secrets |

### Example config.toml

```toml
default_profile = "production"
default_region = "uk"
default_format = "json"

[profiles.production]
name = "production"
client_id = "your-client-id"
region = "uk"

[profiles.staging]
name = "staging"
client_id = "staging-client-id"
region = "uk"
```

### Example credentials.toml

```toml
[production]
client_secret = "your-secret"
api_key = "your-api-key"

[staging]
client_secret = "staging-secret"
api_key = "staging-api-key"
```

!!! warning
    The credentials file contains sensitive information. Ensure it has appropriate permissions (600).
