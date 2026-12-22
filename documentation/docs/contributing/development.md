# Development

This guide covers setting up a development environment and contributing code to the Intelliflo CLI.

## Prerequisites

- **Rust 1.75+** - Install from [rustup.rs](https://rustup.rs)
- **Git** - For version control
- **OpenSSL** - Required for TLS (Linux)

### Linux Dependencies

Debian/Ubuntu:

```bash
sudo apt-get install build-essential pkg-config libssl-dev
```

Fedora/RHEL:

```bash
sudo dnf install gcc openssl-devel
```

## Getting Started

### Clone the Repository

```bash
git clone https://github.com/dipankar/intelliflo-cli.git
cd intelliflo-cli
```

### Build

```bash
# Debug build (faster compilation)
cargo build

# Release build (optimized)
cargo build --release
```

### Run

```bash
# Run debug build
cargo run -- --help

# Run with arguments
cargo run -- clients list --top 10

# Run release build
./target/release/intelliflo --help
```

### Test

```bash
# Run all tests
cargo test

# Run tests for specific crate
cargo test -p intelliflo-api

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

### Format & Lint

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt --check

# Lint
cargo clippy

# Lint with warnings as errors
cargo clippy -- -D warnings
```

## Project Structure

```
intelliflo-cli/
├── Cargo.toml              # Workspace configuration
├── crates/
│   ├── intelliflo/         # CLI binary
│   ├── intelliflo-api/     # API client library
│   └── intelliflo-config/  # Configuration management
└── documentation/          # MkDocs documentation
```

See [Architecture](architecture.md) for detailed crate descriptions.

## Development Workflow

### 1. Create a Branch

```bash
git checkout -b feature/my-feature
# or
git checkout -b fix/bug-description
```

### 2. Make Changes

- Follow existing code style
- Add tests for new functionality
- Update documentation as needed

### 3. Run Checks

```bash
# Format
cargo fmt

# Lint
cargo clippy

# Test
cargo test

# Build
cargo build
```

### 4. Commit

```bash
git add .
git commit -m "feat: add new feature"
```

Follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` - New feature
- `fix:` - Bug fix
- `docs:` - Documentation
- `refactor:` - Code refactoring
- `test:` - Tests
- `chore:` - Maintenance

### 5. Push & Create PR

```bash
git push origin feature/my-feature
```

Then create a Pull Request on GitHub.

## Adding a New Command

### 1. Define the Command

Edit `crates/intelliflo/src/cli.rs`:

```rust
#[derive(Subcommand)]
pub enum MyResourceAction {
    /// List resources
    List(ListOptions),

    /// Get a resource by ID
    Get {
        /// Resource ID
        id: i64,
    },
}
```

### 2. Implement the Handler

Create `crates/intelliflo/src/commands/myresource.rs`:

```rust
use crate::cli::{MyResourceAction, MyResourceCommand};
use crate::commands::fetch_list;
use crate::context::Context;
use crate::error::CliError;
use crate::output::{Output, OutputExt};

pub async fn execute(
    cmd: MyResourceCommand,
    ctx: &Context,
    output: &dyn Output,
) -> Result<(), CliError> {
    match cmd.action {
        MyResourceAction::List(opts) => {
            // fetch_list applies --filter/--order-by/--top/--skip/--all/--limit
            let page = fetch_list(&opts, |params| async move {
                ctx.client.my_resource().list(params).await
            })
            .await?;
            output.print_list(&serde_json::Value::Array(page.items), &page.meta)?;
        }
        MyResourceAction::Get { id } => {
            let resource = ctx.client.my_resource().get(id).await?;
            output.print_data(&resource)?;
        }
    }
    Ok(())
}
```

### 3. Add API Endpoint

Edit `crates/intelliflo-api/src/endpoints/`:

```rust
pub struct MyResourceEndpoint<'a> {
    client: &'a IntellifloClient,
}

impl<'a> MyResourceEndpoint<'a> {
    pub async fn list(&self, opts: ListOptions) -> Result<PagedResponse<MyResource>, ApiError> {
        let path = "/myresources";
        let query = opts.to_query_string();
        self.client.get(&format!("{}?{}", path, query)).await
    }

    pub async fn get(&self, id: i64) -> Result<MyResource, ApiError> {
        self.client.get(&format!("/myresources/{}", id)).await
    }
}
```

### 4. Add Model

Create `crates/intelliflo-api/src/models/myresource.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MyResource {
    pub id: i64,
    pub name: String,
}
```

### 5. Register in Main

Edit `crates/intelliflo/src/main.rs`:

```rust
Commands::MyResource(cmd) => {
    commands::myresource::execute(cmd, &ctx, output.as_ref()).await?;
}
```

## Testing

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_something() {
        assert_eq!(2 + 2, 4);
    }
}
```

### Integration Tests

Create `crates/intelliflo-api/tests/`:

```rust
#[tokio::test]
async fn test_api_call() {
    // Setup mock server or use test credentials
}
```

### Manual Testing

```bash
# Set up test credentials
export INTELLIFLO_CLIENT_ID=test
export INTELLIFLO_CLIENT_SECRET=test
export INTELLIFLO_API_KEY=test

# Run commands
cargo run -- tenants current
```

## Documentation

### Code Documentation

```rust
/// Brief description of the function.
///
/// More detailed explanation if needed.
///
/// # Arguments
///
/// * `arg` - Description of the argument
///
/// # Returns
///
/// Description of return value
///
/// # Examples
///
/// ```
/// let result = my_function(arg);
/// ```
pub fn my_function(arg: Type) -> Result {
    // ...
}
```

### User Documentation

Edit files in `documentation/docs/`:

```bash
# Preview documentation
cd documentation
mkdocs serve
```

## Debugging

### Verbose Logging

```bash
RUST_LOG=debug cargo run -- clients list
```

### Tracing

The codebase uses `tracing` for structured logging:

```rust
use tracing::{debug, info, instrument};

#[instrument]
pub async fn my_function() {
    debug!("Processing request");
}
```

## Release Process

The CLI is not published to crates.io. To cut a version:

1. Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading
2. Update `version` in the workspace `Cargo.toml`
3. Merge to `main`
4. Tag the commit and push the tag (e.g. `git tag v0.1.1 && git push origin v0.1.1`)

Pushing the tag runs `.github/workflows/release.yml`, which creates the GitHub Release with that `CHANGELOG.md` section as its notes. The job fails if the section is missing.

Users install a tag with `cargo install --git https://github.com/dipankar/intelliflo-cli --tag v0.1.1 intelliflo`.

## Getting Help

- [GitHub Issues](https://github.com/dipankar/intelliflo-cli/issues)
