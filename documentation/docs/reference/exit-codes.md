# Exit Codes

The Intelliflo CLI uses exit codes to indicate the result of command execution.

## Exit Code Reference

| Code | Name | Description |
|------|------|-------------|
| 0 | Success | Command completed successfully |
| 1 | API Error | Error from the Intelliflo API |
| 2 | Configuration Error | CLI configuration issue |
| 3 | Invalid Input | Invalid command arguments or data |
| 4 | IO Error | File or network IO error |
| 5 | JSON Error | JSON parsing or serialization error |
| 6 | Output Error | Error formatting or writing output |

## Detailed Descriptions

### Exit Code 0: Success

The command completed successfully.

```bash
intelliflo clients get 12345
echo $?  # 0
```

### Exit Code 1: API Error

An error was returned from the Intelliflo API. Check the JSON output for details.

```bash
intelliflo clients get 99999999
echo $?  # 1
```

Output:
```json
{
  "type": "api_error",
  "message": "Not found",
  "code": "NOT_FOUND",
  "status": 404
}
```

Common API errors:

| Status | Code | Description |
|--------|------|-------------|
| 400 | BAD_REQUEST | Invalid request data |
| 401 | UNAUTHORIZED | Authentication failed |
| 403 | FORBIDDEN | Access denied |
| 404 | NOT_FOUND | Resource not found |
| 409 | CONFLICT | Resource conflict |
| 422 | VALIDATION_ERROR | Validation failed |
| 429 | RATE_LIMITED | Too many requests |
| 500 | SERVER_ERROR | Internal server error |

### Exit Code 2: Configuration Error

There is an issue with CLI configuration.

```bash
intelliflo clients list --profile nonexistent
echo $?  # 2
```

Output:
```json
{
  "type": "configuration_error",
  "message": "Profile 'nonexistent' not found",
  "code": "CONFIG_ERROR"
}
```

Common causes:

- Profile not found
- Missing credentials
- Invalid configuration file

### Exit Code 3: Invalid Input

The command arguments or input data are invalid.

```bash
intelliflo clients create --data '{invalid json}'
echo $?  # 3
```

Output:
```json
{
  "type": "input_error",
  "message": "Invalid JSON data",
  "code": "INVALID_INPUT"
}
```

Common causes:

- Invalid JSON in `--data`
- Missing required arguments
- Invalid filter expression

### Exit Code 4: IO Error

A file or network operation failed.

```bash
intelliflo clients create --file /nonexistent/file.json
echo $?  # 4
```

Output:
```json
{
  "type": "io_error",
  "message": "No such file or directory",
  "code": "IO_ERROR"
}
```

Common causes:

- File not found
- Permission denied
- Network timeout

### Exit Code 5: JSON Error

JSON parsing or serialization failed.

```bash
echo "not json" | intelliflo clients create --stdin
echo $?  # 5
```

Output:
```json
{
  "type": "json_error",
  "message": "expected value at line 1 column 1",
  "code": "JSON_ERROR"
}
```

### Exit Code 6: Output Error

Error formatting or writing output.

Output:
```json
{
  "type": "output_error",
  "message": "Failed to write output",
  "code": "OUTPUT_ERROR"
}
```

## Using Exit Codes in Scripts

### Basic Check

```bash
if intelliflo clients get 12345 > /dev/null 2>&1; then
  echo "Success"
else
  echo "Failed with exit code: $?"
fi
```

### Specific Error Handling

```bash
intelliflo clients get 12345
exit_code=$?

case $exit_code in
  0) echo "Success" ;;
  1) echo "API error - check response" ;;
  2) echo "Configuration issue" ;;
  3) echo "Invalid input" ;;
  4) echo "IO error" ;;
  5) echo "JSON parsing error" ;;
  6) echo "Output error" ;;
  *) echo "Unknown error: $exit_code" ;;
esac
```

### Combining with JSON Error Parsing

```bash
output=$(intelliflo clients get 12345 2>&1)
exit_code=$?

if [ $exit_code -ne 0 ]; then
  error_type=$(echo "$output" | jq -r '.type')
  error_msg=$(echo "$output" | jq -r '.message')
  echo "Error ($error_type): $error_msg"
  exit $exit_code
fi

echo "$output" | jq '.person'
```

### Retry on Specific Errors

```bash
#!/bin/bash
max_retries=3
retry_count=0

while [ $retry_count -lt $max_retries ]; do
  output=$(intelliflo clients list 2>&1)
  exit_code=$?

  if [ $exit_code -eq 0 ]; then
    echo "$output"
    exit 0
  fi

  # Only retry on API errors with status >= 500
  status=$(echo "$output" | jq -r '.status // 0')
  if [ "$status" -lt 500 ]; then
    echo "$output"
    exit $exit_code
  fi

  retry_count=$((retry_count + 1))
  echo "Retry $retry_count of $max_retries..." >&2
  sleep $((retry_count * 2))
done

echo "Max retries exceeded" >&2
exit 1
```

## Exit Code Mapping

The CLI maps internal errors to exit codes:

| Error Type | Exit Code |
|------------|-----------|
| `ApiError` | 1 |
| `ConfigError` | 2 |
| `InvalidInput` | 3 |
| `IoError` | 4 |
| `JsonError` | 5 |
| `OutputError` | 6 |
