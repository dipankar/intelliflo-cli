# Scripting

The Intelliflo CLI is designed for shell scripting and automation. This guide covers common patterns and best practices.

## Basics

### JSON Output

All commands output JSON by default, making them easy to parse:

```bash
# Get a value with jq
intelliflo clients get 12345 | jq '.person.firstName'

# Get multiple values
intelliflo clients get 12345 | jq '{id, name: .person.firstName}'
```

### Exit Codes

Check exit codes in scripts:

```bash
if intelliflo clients exists 12345 | jq -e '.exists' > /dev/null 2>&1; then
  echo "Client exists"
else
  echo "Client not found"
fi
```

### Environment Variables

Set credentials via environment:

```bash
export INTELLIFLO_CLIENT_ID="your-client-id"
export INTELLIFLO_CLIENT_SECRET="your-secret"
export INTELLIFLO_API_KEY="your-api-key"
export INTELLIFLO_REGION="uk"
```

## Common Patterns

### Iterate Over Results

```bash
#!/bin/bash
# Process all Gold clients

intelliflo clients list --filter "segment eq 'Gold'" --top 100 | \
  jq -r '.items[].id' | \
  while read -r client_id; do
    echo "Processing client: $client_id"
    intelliflo clients get "$client_id" | jq '.person'
  done
```

### Paginate Through All Results

```bash
#!/bin/bash
# Get all clients (handling pagination)

skip=0
top=100

while true; do
  result=$(intelliflo clients list --top $top --skip $skip)

  # Process current page
  echo "$result" | jq -r '.items[].id'

  # Check for more
  has_more=$(echo "$result" | jq -r '.hasMore')
  if [ "$has_more" != "true" ]; then
    break
  fi

  skip=$((skip + top))
done
```

### Create from CSV

```bash
#!/bin/bash
# Import clients from CSV

while IFS=',' read -r first_name last_name email; do
  # Skip header
  [ "$first_name" = "firstName" ] && continue

  intelliflo clients create --data "{
    \"person\": {
      \"firstName\": \"$first_name\",
      \"lastName\": \"$last_name\"
    },
    \"email\": \"$email\"
  }"
done < clients.csv
```

### Export to CSV

```bash
#!/bin/bash
# Export clients to CSV

echo "id,firstName,lastName,segment" > clients.csv

intelliflo clients list --top 1000 | \
  jq -r '.items[] | [.id, .person.firstName, .person.lastName, .segment] | @csv' \
  >> clients.csv
```

### Batch Update

```bash
#!/bin/bash
# Update segment for multiple clients

client_ids="12345 12346 12347"

for id in $client_ids; do
  echo "Updating client $id..."
  intelliflo clients update "$id" --patch --data '{"segment": "Platinum"}'
done
```

### Conditional Operations

```bash
#!/bin/bash
# Archive inactive clients

intelliflo clients list --filter "status eq 'Inactive'" --top 100 | \
  jq -r '.items[].id' | \
  while read -r client_id; do
    # Check if client has plans
    plans=$(intelliflo plans list "$client_id" | jq '.count')

    if [ "$plans" = "0" ]; then
      echo "Archiving client $client_id (no plans)"
      intelliflo clients update "$client_id" --patch --data '{"archived": true}'
    else
      echo "Skipping client $client_id ($plans plans)"
    fi
  done
```

## Error Handling

### Check for Errors

```bash
#!/bin/bash
# Create client with error handling

result=$(intelliflo clients create --data '{
  "person": {"firstName": "John", "lastName": "Smith"}
}')

# Check if error
if echo "$result" | jq -e '.type' > /dev/null 2>&1; then
  error_type=$(echo "$result" | jq -r '.type')
  error_msg=$(echo "$result" | jq -r '.message')
  echo "Error: $error_type - $error_msg" >&2
  exit 1
fi

# Success - get the ID
client_id=$(echo "$result" | jq -r '.id')
echo "Created client: $client_id"
```

### Retry on Failure

```bash
#!/bin/bash
# Retry with exponential backoff

max_retries=3
retry_delay=1

run_with_retry() {
  local cmd="$1"
  local attempt=1

  while [ $attempt -le $max_retries ]; do
    result=$(eval "$cmd")

    # Check for server errors (status >= 500)
    status=$(echo "$result" | jq -r '.status // 0')

    if [ "$status" -lt 500 ]; then
      echo "$result"
      return 0
    fi

    echo "Attempt $attempt failed, retrying in ${retry_delay}s..." >&2
    sleep $retry_delay
    retry_delay=$((retry_delay * 2))
    attempt=$((attempt + 1))
  done

  echo "Max retries exceeded" >&2
  return 1
}

run_with_retry "intelliflo tenants current"
```

## Data Transformation

### Transform JSON

```bash
# Convert to different format
intelliflo clients list | jq '[.items[] | {
  id,
  fullName: "\(.person.firstName) \(.person.lastName)",
  segment
}]'
```

### Aggregate Data

```bash
# Count by segment
intelliflo clients list --top 1000 | \
  jq '.items | group_by(.segment) | map({segment: .[0].segment, count: length})'
```

### Join Data

```bash
#!/bin/bash
# Get clients with their plans

intelliflo clients list --top 10 | jq -r '.items[].id' | \
  while read -r client_id; do
    client=$(intelliflo clients get "$client_id")
    plans=$(intelliflo plans list "$client_id" | jq '.items')

    echo "$client" | jq --argjson plans "$plans" '. + {plans: $plans}'
  done | jq -s '.'
```

## Parallel Processing

### GNU Parallel

```bash
#!/bin/bash
# Process clients in parallel

# Get client IDs
intelliflo clients list --top 100 | jq -r '.items[].id' > /tmp/client_ids.txt

# Process in parallel (4 jobs)
cat /tmp/client_ids.txt | parallel -j4 '
  echo "Processing {}"
  intelliflo clients get {} | jq ".person"
'
```

### Background Jobs

```bash
#!/bin/bash
# Run multiple queries in background

intelliflo clients list --filter "segment eq 'Gold'" > /tmp/gold.json &
pid1=$!

intelliflo clients list --filter "segment eq 'Platinum'" > /tmp/platinum.json &
pid2=$!

# Wait for both
wait $pid1 $pid2

# Combine results
jq -s '.[0].items + .[1].items' /tmp/gold.json /tmp/platinum.json
```

## CI/CD Integration

### GitHub Actions

```yaml
name: Sync Clients

on:
  schedule:
    - cron: '0 6 * * *'  # Daily at 6 AM

jobs:
  sync:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3

      - name: Install Intelliflo CLI
        run: cargo install --git https://github.com/dipankar/intelliflo-cli intelliflo

      - name: Export Clients
        env:
          INTELLIFLO_CLIENT_ID: ${{ secrets.INTELLIFLO_CLIENT_ID }}
          INTELLIFLO_CLIENT_SECRET: ${{ secrets.INTELLIFLO_CLIENT_SECRET }}
          INTELLIFLO_API_KEY: ${{ secrets.INTELLIFLO_API_KEY }}
          INTELLIFLO_REGION: uk
        run: |
          intelliflo clients list --top 1000 > clients.json

      - name: Upload Artifact
        uses: actions/upload-artifact@v3
        with:
          name: clients
          path: clients.json
```

### Docker

```dockerfile
FROM rust:1.75 as builder
RUN cargo install --git https://github.com/dipankar/intelliflo-cli intelliflo

FROM debian:bookworm-slim
COPY --from=builder /usr/local/cargo/bin/intelliflo /usr/local/bin/
ENTRYPOINT ["intelliflo"]
```

```bash
# Run in Docker
docker run -e INTELLIFLO_CLIENT_ID=xxx \
           -e INTELLIFLO_CLIENT_SECRET=xxx \
           -e INTELLIFLO_API_KEY=xxx \
           intelliflo-cli clients list
```

## Useful Aliases

Add to your `.bashrc` or `.zshrc`:

```bash
# Aliases
alias ifl='intelliflo'
alias ifl-clients='intelliflo clients'
alias ifl-plans='intelliflo plans'

# Functions
ifl-search() {
  intelliflo clients list --filter "contains(person.lastName, '$1')"
}

ifl-export() {
  intelliflo clients list --top 1000 | jq -r '.items[] | [.id, .person.firstName, .person.lastName] | @csv'
}
```

## Best Practices

1. **Use jq for JSON processing** - It's faster than Python for simple transformations
2. **Handle pagination** - Don't assume all data fits in one request
3. **Check exit codes** - Always verify command success
4. **Use environment variables** - Never hardcode credentials
5. **Rate limit** - Add delays for bulk operations
6. **Log operations** - Keep audit trails for automation
7. **Test with `--top 1`** - Verify commands before running on full dataset
