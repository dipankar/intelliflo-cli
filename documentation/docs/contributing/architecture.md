# Architecture

This document describes the architecture and design decisions of the Intelliflo CLI.

## Overview

The CLI is organized as a Cargo workspace with three crates:

```
intelliflo-cli/
├── crates/
│   ├── intelliflo/           # CLI binary
│   ├── intelliflo-api/       # API client library
│   └── intelliflo-config/    # Configuration management
└── Cargo.toml                # Workspace configuration
```

## Crate Responsibilities

### intelliflo (CLI Binary)

The main CLI application. Responsibilities:

- **Argument parsing** - Using Clap 4 with derive macros
- **Command routing** - Dispatching to command handlers
- **Output formatting** - JSON and table output
- **Error handling** - User-friendly error messages

```
crates/intelliflo/src/
├── main.rs           # Entry point
├── cli.rs            # Clap command definitions
├── commands/         # Command handlers
│   ├── mod.rs
│   ├── clients.rs
│   ├── plans.rs
│   └── ...
├── context.rs        # Runtime context
├── error.rs          # Error types
└── output/           # Output formatting
    ├── mod.rs
    ├── json.rs
    └── table.rs
```

### intelliflo-api (API Client)

Standalone API client library. Responsibilities:

- **HTTP communication** - Using reqwest
- **Authentication** - OAuth2 token management
- **Request/response handling** - Serialization, error mapping
- **Endpoint implementations** - Type-safe API methods

```
crates/intelliflo-api/src/
├── lib.rs            # Public exports
├── client.rs         # HTTP client implementation
├── error.rs          # API error types
├── pagination.rs     # Paged response handling
├── auth/             # Authentication
│   ├── mod.rs
│   ├── oauth.rs      # Token manager
│   └── token_cache.rs
├── endpoints/        # API endpoints
│   ├── mod.rs
│   ├── clients.rs
│   ├── plans.rs
│   └── ...
└── models/           # Data models
    ├── mod.rs
    ├── client.rs
    ├── plan.rs
    └── ...
```

### intelliflo-config (Configuration)

Configuration management library. Responsibilities:

- **Config file handling** - TOML reading/writing
- **Profile management** - Multiple named profiles
- **Credential storage** - Secure secret handling
- **Environment variables** - Override support

```
crates/intelliflo-config/src/
├── lib.rs            # Public exports
├── config.rs         # Config file handling
├── profile.rs        # Profile management
├── env.rs            # Environment variables
└── error.rs          # Config errors
```

## Design Decisions

### Workspace Structure

The workspace structure provides:

- **Separation of concerns** - Each crate has a single responsibility
- **Reusability** - API client can be used independently
- **Testability** - Each crate can be tested in isolation
- **Build parallelism** - Crates build in parallel

### Clap 4 with Derive

We use Clap 4's derive macros for argument parsing:

```rust
#[derive(Parser)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(long, global = true, default_value = "json")]
    pub format: OutputFormat,
}
```

Benefits:

- Type-safe argument handling
- Automatic help generation
- Environment variable support
- Global options propagation

### Async/Await

The CLI uses Tokio for async runtime:

```rust
#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    execute(cli).await
}
```

Benefits:

- Efficient I/O handling
- Concurrent operations when needed
- Consistent with modern Rust practices

### Error Handling

Errors use `thiserror` for deriving:

```rust
#[derive(Error, Debug)]
pub enum CliError {
    #[error(transparent)]
    Api(#[from] ApiError),

    #[error("Invalid input: {0}")]
    InvalidInput(String),
}
```

Benefits:

- Automatic `From` implementations
- Structured error types
- JSON serialization for output

### Output as Trait

Output is abstracted as a trait for flexibility:

```rust
pub trait Output {
    fn print(&self, data: &serde_json::Value) -> Result<()>;
    fn print_list(&self, items: &serde_json::Value, count: Option<i64>, has_more: bool) -> Result<()>;
    fn print_error(&self, error: &serde_json::Value);
    fn print_success(&self, message: &str);
}
```

Benefits:

- Easy to add new output formats
- Testable (mock output)
- Clean separation from business logic

### Secret Handling

Secrets use the `secrecy` crate:

```rust
use secrecy::{ExposeSecret, Secret};

pub struct Credentials {
    pub client_id: String,
    pub client_secret: Secret<String>,
    pub api_key: Secret<String>,
}
```

Benefits:

- Secrets aren't accidentally printed
- Explicit `expose_secret()` required
- Debug implementations hide secrets

## Data Flow

### Command Execution

```
User Input
    │
    ▼
┌─────────────────┐
│  Clap Parser    │  Parse arguments
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Context::new() │  Load config, create client
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Command Handler │  Execute business logic
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│   API Client    │  Make HTTP requests
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Output Formatter│  Format and display
└─────────────────┘
```

### Authentication Flow

```
┌─────────────────┐
│  TokenManager   │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Check Cache    │◄─── Valid? Return cached token
└────────┬────────┘
         │ Expired/Missing
         ▼
┌─────────────────┐
│ Request Token   │  POST /connect/token
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Cache Token    │  Store with expiry
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│ Return Token    │
└─────────────────┘
```

## Extension Points

### Adding Output Formats

1. Implement the `Output` trait
2. Add format variant to `OutputFormat` enum
3. Create instance in output factory

### Adding API Endpoints

1. Create endpoint struct in `endpoints/`
2. Implement methods using `IntellifloClient`
3. Add models in `models/`
4. Export from `lib.rs`

### Adding Commands

1. Define in `cli.rs` using Clap derive
2. Create handler in `commands/`
3. Route in `main.rs`

## Performance Considerations

### Release Build Optimization

```toml
[profile.release]
lto = true
codegen-units = 1
strip = true
```

- **LTO** - Link-time optimization for smaller binaries
- **Single codegen unit** - Better optimization
- **Strip** - Remove debug symbols

### Token Caching

Tokens are cached in memory to avoid repeated OAuth requests:

```rust
pub struct TokenManager {
    cached_token: Arc<RwLock<Option<CachedToken>>>,
}
```

### Connection Pooling

The HTTP client uses connection pooling via reqwest's default behavior.

## Testing Strategy

### Unit Tests

Each module has unit tests:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_functionality() {
        // ...
    }
}
```

### Integration Tests

Integration tests use mock servers or test credentials.

### Manual Testing

Manual testing against real API with test credentials.

## Dependencies

Key dependencies:

| Crate | Purpose |
|-------|---------|
| `clap` | Argument parsing |
| `tokio` | Async runtime |
| `reqwest` | HTTP client |
| `serde` | Serialization |
| `secrecy` | Secret handling |
| `thiserror` | Error deriving |
| `tracing` | Logging |
| `tabled` | Table output |
| `directories` | Config paths |
