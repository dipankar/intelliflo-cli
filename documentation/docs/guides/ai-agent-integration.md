# AI Agent Integration

The Intelliflo CLI is designed for integration with AI agents and LLM-based automation tools. This guide covers best practices for building AI-powered workflows.

## Design Principles

The CLI is built with AI agents in mind:

1. **JSON-First Output**: Results are JSON on stdout by default; logs and errors go to stderr
2. **Structured Errors**: One line of JSON on stderr with `code`, `message` and, where useful, `hint`
3. **Predictable Exit Codes**: Each failure class has its own exit code (see below)
4. **Built-in Retries**: 429 and transient 5xx/network failures are retried with backoff before an error is reported
5. **Safe Previews**: `--dry-run` shows the request a mutating command would send, without sending it
6. **Comprehensive Help**: Every command has detailed `--help` output

## Output Format

### Success Response

```json
{
  "success": true,
  "data": {
    "id": 12345,
    "person": { "firstName": "John", "lastName": "Smith" }
  }
}
```

### List Response

```json
{
  "success": true,
  "data": [...],
  "count": 25,
  "has_more": true,
  "total_count": 150,
  "next_skip": 25
}
```

Use `--all` (every page) or `--limit N` (first N items) instead of paging manually.

### Error Response (stderr)

```json
{"success":false,"error":{"code":"NOT_FOUND","message":"clients with id 99999999 not found","hint":"Check the ID(s) and that they belong to this tenant","type":"not_found","status":404}}
```

### Exists Check

```json
{"success": true, "exists": true}
```

## Exit Codes

| Code | Description | Action |
|------|-------------|--------|
| 0 | Success | Continue workflow |
| 1 | General / API error | Read `error.message` (and `validation_errors` for 422) |
| 2 | Usage error | Fix arguments or input JSON |
| 3 | Auth / config error | Fix credentials; see `error.hint` |
| 4 | Not found | The ID does not exist for this tenant |
| 5 | Rate limited | Wait `error.retry_after_secs`, then retry |
| 6 | Network / timeout | Retry later or raise `--timeout` |

See [Exit Codes](../reference/exit-codes.md) for every error code.

## Tool Schema for LLMs

Here's a tool schema suitable for LLM function calling:

```json
{
  "name": "intelliflo_cli",
  "description": "Execute Intelliflo CLI commands to manage CRM data",
  "parameters": {
    "type": "object",
    "properties": {
      "command": {
        "type": "string",
        "description": "The CLI command to execute (e.g., 'clients list', 'clients get 12345')"
      },
      "options": {
        "type": "object",
        "properties": {
          "filter": {"type": "string"},
          "top": {"type": "integer"},
          "skip": {"type": "integer"},
          "order_by": {"type": "string"},
          "data": {"type": "string"},
          "file": {"type": "string"}
        }
      }
    },
    "required": ["command"]
  }
}
```

## Common Agent Patterns

### Resource Discovery

```python
# Check if resource exists before operating
result = run("intelliflo clients exists 12345")
if json.loads(result)["exists"]:
    # Proceed with operations
    client = run("intelliflo clients get 12345")
```

### Search and Retrieve

```python
# Search for clients
results = run("intelliflo clients list --filter \"person.firstName eq 'John'\" --top 10")
clients = json.loads(results)["items"]

# Get details for each
for client in clients:
    details = run(f"intelliflo clients get {client['id']}")
```

### Create with Validation

```python
# Create a client
data = {
    "person": {
        "firstName": "John",
        "lastName": "Smith"
    }
}
proc = subprocess.run(
    ["intelliflo", "clients", "create", "--data", json.dumps(data)],
    capture_output=True, text=True,
)

# Check for errors: non-zero exit code, error JSON on stderr
if proc.returncode != 0:
    error = json.loads(proc.stderr.strip().splitlines()[-1])["error"]
    handle_error(error["code"], error["message"], error.get("hint"))
else:
    new_client_id = json.loads(proc.stdout)["data"]["id"]
```

### Batch Operations

```python
# Process multiple clients
clients_result = run("intelliflo clients list --top 100")
clients = json.loads(clients_result)["data"]

for client in clients:
    # Update each client
    update_data = {"segment": "Gold"}
    run(f"intelliflo clients update {client['id']} --patch --data '{json.dumps(update_data)}'")
```

## Integration Examples

### Python Wrapper

```python
import subprocess
import json
from typing import Optional, Any

class IntellifloClient:
    def __init__(self, profile: Optional[str] = None):
        self.profile = profile

    def _run(self, args: list) -> dict:
        cmd = ["intelliflo"]
        if self.profile:
            cmd.extend(["--profile", self.profile])
        cmd.extend(args)

        result = subprocess.run(cmd, capture_output=True, text=True)

        if result.returncode != 0:
            error = json.loads(result.stdout or result.stderr)
            raise Exception(f"CLI error: {error}")

        return json.loads(result.stdout)

    def list_clients(self, filter: str = None, top: int = 25) -> list:
        args = ["clients", "list", "--top", str(top)]
        if filter:
            args.extend(["--filter", filter])
        result = self._run(args)
        return result["items"]

    def get_client(self, client_id: int) -> dict:
        return self._run(["clients", "get", str(client_id)])

    def create_client(self, data: dict) -> dict:
        return self._run(["clients", "create", "--data", json.dumps(data)])

# Usage
client = IntellifloClient(profile="production")
clients = client.list_clients(filter="segment eq 'Gold'")
```

### LangChain Tool

```python
from langchain.tools import BaseTool
import subprocess
import json

class IntellifloTool(BaseTool):
    name = "intelliflo"
    description = """
    Execute Intelliflo CLI commands. Available commands:
    - clients list [--filter EXPR] [--top N]: List clients
    - clients get ID: Get client details
    - clients create --data JSON: Create a client
    - plans list CLIENT_ID: List plans for a client
    - tenants current: Get current tenant info
    """

    def _run(self, command: str) -> str:
        result = subprocess.run(
            f"intelliflo {command}",
            shell=True,
            capture_output=True,
            text=True
        )
        return result.stdout or result.stderr

    async def _arun(self, command: str) -> str:
        return self._run(command)
```

### Claude/GPT Function

```python
def call_intelliflo(command: str, options: dict = None) -> dict:
    """
    Execute an Intelliflo CLI command.

    Args:
        command: The command to execute (e.g., "clients list")
        options: Optional parameters (filter, top, skip, data)

    Returns:
        JSON response from the CLI
    """
    cmd_parts = ["intelliflo"] + command.split()

    if options:
        if "filter" in options:
            cmd_parts.extend(["--filter", options["filter"]])
        if "top" in options:
            cmd_parts.extend(["--top", str(options["top"])])
        if "skip" in options:
            cmd_parts.extend(["--skip", str(options["skip"])])
        if "data" in options:
            cmd_parts.extend(["--data", json.dumps(options["data"])])

    result = subprocess.run(cmd_parts, capture_output=True, text=True)
    return json.loads(result.stdout)
```

## Error Handling

### Retry Logic

The CLI already retries 429 (honouring `Retry-After`), 502/503/504, timeouts and connection failures with exponential backoff (`--max-retries`, default 3). Exit code 5 or 6 means those retries were exhausted; an agent can wait and try again later:

```python
import json
import subprocess
import time

def run_cli(args: list[str]) -> dict:
    proc = subprocess.run(["intelliflo", *args], capture_output=True, text=True)
    if proc.returncode == 0:
        return json.loads(proc.stdout)
    error = json.loads(proc.stderr.strip().splitlines()[-1])["error"]
    if proc.returncode == 5:  # rate limited after retries
        time.sleep(error.get("retry_after_secs") or 60)
        return run_cli(args)
    raise RuntimeError(f"{error['code']}: {error['message']} ({error.get('hint')})")
```

### Graceful Degradation

```python
def get_client_safe(client_id: int) -> Optional[dict]:
    """Get a client, returning None if not found."""
    try:
        result = run(f"intelliflo clients get {client_id}")
        output = json.loads(result)

        if "type" in output and output.get("code") == "NOT_FOUND":
            return None

        return output
    except Exception:
        return None
```

## Best Practices

### 1. Use Existence Checks

Before operating on a resource, verify it exists:

```bash
if intelliflo clients exists 12345 | jq -e '.exists' > /dev/null; then
  intelliflo clients get 12345
fi
```

### 2. Handle Pagination

Don't assume all data fits in one request:

```python
def get_all_clients():
    # --all follows every page; use --limit N to cap the number of items
    result = run("intelliflo clients list --all --top 100")
    return json.loads(result)["data"]
```

### 3. Validate Input Data

Before creating/updating, validate data structure:

```python
def create_client(data: dict) -> dict:
    # Validate required fields
    if "person" not in data:
        raise ValueError("person is required")
    if "firstName" not in data["person"]:
        raise ValueError("person.firstName is required")

    return run(f"intelliflo clients create --data '{json.dumps(data)}'")
```

### 4. Log Operations

Keep an audit trail of AI agent actions:

```python
import logging

logger = logging.getLogger("intelliflo_agent")

def execute_command(command: str) -> dict:
    logger.info(f"Executing: {command}")
    result = run(command)
    output = json.loads(result)

    if "type" in output:
        logger.error(f"Error: {output}")
    else:
        logger.info(f"Success: {output.get('id', 'ok')}")

    return output
```

## Security Considerations

1. **Never expose credentials** in agent prompts or logs
2. **Validate AI-generated data** before writing to the API
3. **Use read-only operations** when possible during exploration
4. **Implement rate limiting** to avoid overwhelming the API
5. **Audit all operations** performed by AI agents
