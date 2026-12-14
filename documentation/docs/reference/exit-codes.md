# Exit Codes

Every command exits with one of these codes. They are stable and safe to branch on in scripts and agents.

## Exit Code Reference

| Code | Name | When |
|------|------|------|
| 0 | Success | The command completed (including `--dry-run`, `--help`, `--version`) |
| 1 | General / API error | API error without a more specific code (400, 409, 422 validation, 500), unexpected response shape |
| 2 | Usage error | Invalid arguments or flags, invalid `--data`/`--file`/`--stdin` JSON, unreadable input file |
| 3 | Auth / config error | 401/403, rejected client credentials, missing credentials, unreadable config file |
| 4 | Not found | HTTP 404, or a named profile that does not exist |
| 5 | Rate limited | HTTP 429 still returned after retries (or `Retry-After` longer than 60 s) |
| 6 | Network / timeout | Connection failure, timeout, or HTTP 502/503/504 after retries |

## Error Output

In JSON mode (the default) an error is printed to **stderr** as a single line of JSON; stdout stays empty.

```json
{"success":false,"error":{"code":"NOT_FOUND","message":"clients with id 99999999 not found","hint":"Check the ID(s) and that they belong to this tenant","type":"not_found","status":404,"resource_type":"clients","resource_id":"99999999"}}
```

| Field | Always present | Description |
|-------|----------------|-------------|
| `code` | yes | Stable machine-readable code (table below) |
| `message` | yes | Human-readable description |
| `type` | yes | Error category (e.g. `not_found`, `api_error`, `usage_error`) |
| `hint` | when useful | Suggested next step |
| `status` | API errors | HTTP status code |
| `api_code`, `details` | when the API sends them | The API's own error code and details |
| `validation_errors` | 422 | List of `{field, code, message}` |
| `retry_after_secs` | 429 | Seconds the API asked to wait (`null` if not sent) |

With `--format table` the same error is printed as `Error:`, `Code:` and `Hint:` lines on stderr.

### Error codes

| Code | Exit | Meaning |
|------|------|---------|
| `USAGE_ERROR` | 2 | Command-line parsing failed |
| `INVALID_INPUT` | 2 | Missing or invalid input (e.g. no `--data`/`--file`/`--stdin`) |
| `INVALID_JSON` | 2 | Input data is not valid JSON or does not match the request shape |
| `IO_ERROR` | 2 | Input file could not be read |
| `AUTH_NOT_CONFIGURED` | 3 | No credentials: no profile selected and no `INTELLIFLO_*` credential variables, or a field is missing |
| `PROFILE_NOT_FOUND` | 3 | The selected profile does not exist (when resolving credentials) |
| `CONFIG_ERROR` | 3 | Config file unreadable or invalid |
| `AUTH_FAILED` | 3 | HTTP 401, or the identity server rejected the client credentials |
| `FORBIDDEN` | 3 | HTTP 403 |
| `OAUTH_ERROR` | 3 | Token request failed for another reason |
| `NOT_FOUND` | 4 | HTTP 404 or unknown profile in `config profile use/delete` |
| `RATE_LIMITED` | 5 | HTTP 429 |
| `TIMEOUT` | 6 | Request timed out (see `--timeout`) |
| `NETWORK_ERROR` | 6 | Connection failed |
| `SERVICE_UNAVAILABLE` | 6 | HTTP 502/503/504 |
| `BAD_REQUEST` | 1 | HTTP 400 (e.g. an invalid OData filter) |
| `CONFLICT` | 1 | HTTP 409 |
| `VALIDATION_FAILED` | 1 | HTTP 422 |
| `SERVER_ERROR` | 1 | HTTP 500 and other 5xx |
| `API_ERROR` | 1 | Any other non-success HTTP status |
| `RESPONSE_PARSE_ERROR` | 1 | The response did not match the expected shape |
| `OUTPUT_ERROR` | 1 | Output could not be written |

## Retries

Before an error is reported, transient failures are retried automatically (`--max-retries`, default 3) with exponential backoff and jitter:

- **429** is retried for every method, waiting for `Retry-After` when the API sends it (up to 60 s).
- **502, 503, 504** and timeouts are retried only for `GET`, `HEAD`, `PUT` and `DELETE`. `POST` and `PATCH` are never retried on these, because the API may already have acted on the request.
- **Connection failures** (the request never reached the server) are retried for every method.
- **401** triggers one token refresh and retry.

So a script does not need its own retry loop for these cases; exit codes 5 and 6 mean retries were exhausted.

## Using Exit Codes in Scripts

```bash
intelliflo clients get 12345 > client.json 2> error.json
case $? in
  0) echo "ok" ;;
  2) echo "bad arguments or input: $(jq -r .error.message error.json)" ;;
  3) echo "check credentials: $(jq -r .error.hint error.json)" ;;
  4) echo "client not found" ;;
  5) echo "rate limited; retry after $(jq -r .error.retry_after_secs error.json)s" ;;
  6) echo "network problem" ;;
  *) echo "API error: $(jq -r .error.message error.json)" ;;
esac
```
