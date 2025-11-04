# Kurusty - AI Agent Development Guide

This file provides guidance for AI coding agents working with the kurusty project. For human-readable documentation, see [README.md](README.md).

## Project Overview

Kurusty is a production-ready Kubernetes client library and CLI tool for Rust, providing idiomatic Rust APIs for managing Kubernetes resources. Built on the kube-rs ecosystem with zero tolerance for TODOs, mocks, or placeholders.

**Version:** 0.1.0
**License:** MIT
**Rust Edition:** 2021
**Minimum Rust Version:** 1.70+
**Kubernetes API Version:** v1.31

## Initial Setup

### Prerequisites

- **Rust 1.70+** with cargo
- **Docker** (for Linux builds)
- **kubectl** (for testing against real clusters)
- Access to a Kubernetes cluster with valid kubeconfig

### Clone and Setup

```bash
git clone https://github.com/epappas/kurusty.git
cd kurusty

# Verify workspace structure
ls -la crates/
# Expected: kurusty-core/, kurusty-cli/, kurusty-examples/
```

### Workspace Structure

This is a Cargo workspace with three crates:

- **kurusty-core/** - Core library (~880 lines)
  - `src/client.rs` - CRUD operations
  - `src/config.rs` - Kubeconfig management
  - `src/error.rs` - Error types (11 types)
  - `src/informer.rs` - Caching pattern
  - `src/workqueue.rs` - Rate-limited queue
  - `src/selectors.rs` - Label/field selectors
  - `src/serialization.rs` - JSON/YAML utilities

- **kurusty-cli/** - CLI binary (~1954 lines)
  - `src/main.rs` - Entry point with clap
  - `src/commands/` - 11 command implementations
  - `src/output/` - 5 output formatters
  - `src/resource/` - Resource type handling

- **kurusty-examples/** - 25 standalone examples
  - `src/bin/*.rs` - Example programs

All dependencies are managed at workspace level in root `Cargo.toml`.

## Building

### Standard Cargo Build

```bash
# Build everything
cargo build --all

# Build release
cargo build --all --release

# Build specific crate
cargo build -p kurusty-core
cargo build -p kurusty-cli --release

# Output location
ls -lh target/release/kurusty  # CLI binary
```

### Docker Build (Linux)

```bash
# Release build (17MB binary)
scripts/build.sh

# Debug build (151MB with symbols)
scripts/build.sh --debug

# Output location
ls -lh build/kurusty
```

**Docker Build Notes:**

- Uses `rustlang/rust:nightly-bookworm` image
- Required for `home` crate which needs edition2024
- Builds from workspace root
- Extracts binary from builder stage

### Native macOS ARM64 Build

```bash
# Release build
scripts/build-arm64.sh

# Debug build
scripts/build-arm64.sh --debug

# Output location
ls -lh build/kurusty
```

**macOS Build Notes:**

- Target: `aarch64-apple-darwin`
- Script auto-installs target if missing
- macOS-only (script checks platform)

### Build Artifacts

All builds output to:

- Cargo: `target/{debug,release}/kurusty`
- Scripts: `build/kurusty`

The `build/` directory is gitignored.

## Testing

### Run All Tests

```bash
# Run all workspace tests
cargo test --all

# Run with output
cargo test --all -- --nocapture

# Run specific crate tests
cargo test -p kurusty-core
cargo test -p kurusty-cli
```

### Run Example Programs

Each example is a standalone binary:

```bash
# List available examples
ls crates/kurusty-examples/src/bin/

# Run specific example
cargo run --bin crud_typed_simple
cargo run --bin informer_typed_simple
cargo run --bin workqueue

# Examples require valid kubeconfig
export KUBECONFIG=~/.kube/config
```

### Integration Testing

Examples serve as integration tests:

```bash
# Test CRUD operations
cargo run --bin crud_typed_simple

# Test informer pattern
cargo run --bin informer_typed_simple

# Test selectors
cargo run --bin label_selectors
cargo run --bin field_selectors
```

### CLI Testing

```bash
# Build and test CLI
cargo build --release -p kurusty-cli
./target/release/kurusty --version
./target/release/kurusty --help

# Test commands (requires cluster)
./target/release/kurusty context list
./target/release/kurusty get pods -n default
```

## Code Conventions

### Critical Rules

**ZERO TOLERANCE POLICY:**

- NO TODOs in code
- NO mocks or stubs
- NO placeholders
- NO fake implementations
- 100% production-ready code only

### SOLID Principles

All code must adhere to SOLID principles:

- **Single Responsibility**: Each function/module has one clear purpose
- **Open/Closed**: Extend via traits, not modification
- **Liskov Substitution**: Subtypes must be substitutable
- **Interface Segregation**: Small, focused traits
- **Dependency Inversion**: Depend on abstractions

### Code Style

**Function Size:**

- Functions MUST be under 50 lines
- If longer, refactor into smaller functions
- Use helper functions liberally

**Error Handling:**

- Fail-fast: Check preconditions early
- Return errors immediately (no nesting)
- Use `?` operator for error propagation
- Never panic in library code

**Naming:**

- Clear, descriptive variable names
- No abbreviations unless standard (e.g., `api`, `cm`)
- Functions: verb_noun pattern (`create_resource`, `list_pods`)
- Types: CamelCase
- Constants: SCREAMING_SNAKE_CASE

**Comments:**

- Prefer clear code over comments
- Document WHY, not WHAT
- Use doc comments for public APIs
- No emoji in code or comments

**Async/Await:**

- All I/O operations must be async
- Use `tokio` runtime
- Return `Result<T>` not `Result<T, Box<dyn Error>>`
- Use explicit error types (see `error.rs`)

### Error Type Design

From `src/error.rs`:

```rust
pub enum KurustyError {
    NotFound,           // 404 errors
    AlreadyExists,      // 422 errors
    Conflict,           // 409 errors
    Serialization(String),
    Config(String),
    ChannelSend(String),
    Kube(kube::Error),
}

// Helper methods
impl KurustyError {
    pub fn is_not_found(&self) -> bool;
    pub fn is_conflict(&self) -> bool;
    pub fn is_already_exists(&self) -> bool;
}
```

Use these helpers for error pattern matching.

### Module Organization

Each crate follows this structure:

```
src/
├── lib.rs          # Public API exports
├── client.rs       # Core functionality
├── error.rs        # Error types
└── (other modules)
```

For CLI:

```
src/
├── main.rs         # Entry point
├── commands/       # Command implementations
│   ├── mod.rs      # Module exports
│   ├── get.rs
│   ├── list.rs
│   └── ...
├── output/         # Output formatters
└── resource/       # Resource types
```

## Development Guidelines

### Adding New CLI Commands

1. Define command in `main.rs`:

```rust
#[derive(Subcommand)]
enum Commands {
    NewCommand {
        #[arg(short, long)]
        option: String,
    },
}
```

2. Create `commands/new_command.rs`:

```rust
use anyhow::Result;
use kube::Client;

pub async fn execute(
    client: Client,
    option: String,
) -> Result<()> {
    // Implementation
    Ok(())
}
```

3. Add to `commands/mod.rs`:

```rust
pub mod new_command;
```

4. Wire in `main.rs`:

```rust
Commands::NewCommand { option } => {
    commands::new_command::execute(client, option).await?;
}
```

### Adding Resource Types

Edit `resource/types.rs`:

```rust
#[derive(Debug, Clone)]
pub enum ResourceType {
    // Add new type
    NewType,
}

impl FromStr for ResourceType {
    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "newtype" | "nt" => Ok(ResourceType::NewType),
            // ...
        }
    }
}
```

Add to `ResourceApi` enum and `new()` method.

### Working with Dependencies

All dependencies are in workspace `Cargo.toml`:

```toml
[workspace.dependencies]
kube = { version = "0.97", features = ["client", "runtime", "derive"] }
k8s-openapi = { version = "0.23", features = ["v1_31"] }
# Add new deps here
```

Use in crate:

```toml
[dependencies]
kube = { workspace = true }
new-dep = { workspace = true }
```

### Generic Resource Operations

Pattern for working with any Kubernetes resource:

```rust
use kube::Api;
use k8s_openapi::Resource;

pub async fn create_resource<K>(
    api: &Api<K>,
    resource: &K,
) -> Result<K>
where
    K: Resource<Scope = NamespaceResourceScope>,
    K: Serialize + DeserializeOwned,
    K: Clone + Debug,
    K::DynamicType: Default,
{
    let created = api
        .create(&PostParams::default(), resource)
        .await?;
    Ok(created)
}
```

Always include these trait bounds for Kubernetes resources.

### Informer Pattern Implementation

Template for creating informers:

```rust
use kurusty_core::informer::Informer;
use std::time::Duration;

let informer = Informer::new()
    .on_add(|resource: &K| {
        // Handle add event
    })
    .on_update(|old: &K, new: &K| {
        // Handle update event
    })
    .on_delete(|resource: &K| {
        // Handle delete event
    });

// Run with 30 second resync
informer.run(api, Duration::from_secs(30)).await?;
```

Informer provides thread-safe cache access.

### WorkQueue Pattern

For rate-limited processing:

```rust
use kurusty_core::workqueue::WorkQueue;
use std::time::Duration;

let queue = WorkQueue::new(
    Duration::from_millis(100),  // base delay
    Duration::from_secs(60),     // max delay
    5                            // max retries
);

queue.add("item".to_string()).await;

while let Some(item) = queue.get().await {
    match process(&item).await {
        Ok(_) => queue.done(item).await,
        Err(_) => {
            if !queue.requeue(item.clone()).await {
                eprintln!("Max retries exceeded");
            }
        }
    }
}
```

### Retry on Conflict

For optimistic concurrency:

```rust
use kurusty_core::retry_on_conflict;

retry_on_conflict(|| async {
    let resource = get_resource(&api, "name").await?;
    // Modify resource
    update_resource(&api, "name", &resource).await
}).await?;
```

Automatically handles 409 Conflict errors with exponential backoff.

## Pull Request Guidelines

### Before Submitting

1. **Build Check:**

   ```bash
   cargo build --all
   cargo build --all --release
   ```

2. **Test Check:**

   ```bash
   cargo test --all
   ```

3. **Lint Check:**

   ```bash
   cargo clippy --all -- -D warnings
   cargo fmt --all -- --check
   ```

4. **No Warnings:**
   - Code must compile without warnings
   - Fix all clippy warnings
   - Run `cargo fmt --all` before commit

### Commit Messages

Follow conventional commits format:

```
type(scope): description

[optional body]

[optional footer]
```

Types:

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation only
- `refactor`: Code refactoring
- `test`: Adding tests
- `chore`: Maintenance tasks

Examples:

```
feat(cli): add support for StatefulSets

fix(informer): resolve race condition in cache update

docs(readme): update API reference examples

refactor(client): simplify error handling in CRUD operations
```

### PR Requirements

- [ ] All tests pass
- [ ] No compiler warnings
- [ ] No clippy warnings
- [ ] Code follows SOLID principles
- [ ] Functions under 50 lines
- [ ] No TODOs or placeholders
- [ ] Proper error handling (no unwrap/expect)
- [ ] Documentation for public APIs
- [ ] Examples added if new feature

### Review Checklist

Reviewers should verify:

- SOLID principles adherence
- Fail-fast error handling
- Proper async/await usage
- No blocking I/O
- Thread-safe if using shared state
- Clear naming and structure
- Test coverage

## Architecture Patterns

### Client Creation Hierarchy

```
create_client()
    ↓ calls
create_client_with_context(None)
    ↓ calls
create_client_with_options(None, None)
    ↓
    [loads kubeconfig from default location]
    [infers config]
    [creates kube::Client]
```

Most specific function at bottom, convenience functions call downward.

### Error Propagation Pattern

```rust
pub async fn example() -> Result<()> {
    // Check preconditions first
    if condition {
        return Err(KurustyError::Config("message".into()));
    }

    // Main logic
    let result = operation().await?;

    // Transform errors
    let processed = result
        .map_err(|e| KurustyError::Kube(e))?;

    Ok(())
}
```

Always return immediately on error. No nested error handling.

### Resource Type Abstraction

Use enums for known types, dynamic for unknown:

```rust
pub enum ResourceType {
    ConfigMap,
    Pod,
    // ... known types
    Dynamic(String),  // Catch-all for CRDs
}
```

### Output Formatting Strategy

```rust
pub trait Formatter {
    fn format<K>(&self, items: &[K]) -> Result<String>
    where K: Serialize;
}
```

Each output format implements this trait.

## Common Gotchas

### Rust Edition for Docker Builds

- Docker builds use nightly due to `home` crate requiring edition2024
- This is normal and expected
- Local builds work with stable Rust 1.70+

### Kubernetes API Compatibility

- Built against v1.31 API
- Generally works with K8s 1.25+
- If API incompatibility, check k8s-openapi version

### Kubeconfig Handling

- Respects `KUBECONFIG` environment variable
- Falls back to `~/.kube/config`
- Use `--kubeconfig` flag to override
- Context precedence: flag > kubeconfig default

### Async Runtime

- Must use `#[tokio::main]` for binaries
- All examples are async
- Don't mix runtimes (tokio only)

### Type Bounds for Generic Functions

When working with Kubernetes resources, always include:

```rust
where
    K: Resource<Scope = NamespaceResourceScope>,
    K: Serialize + DeserializeOwned,
    K: Clone + Debug,
    K::DynamicType: Default,
```

Missing any trait bound will cause compilation errors.

### Label Selector Syntax

Supported operators:

- `=` or `==` - Equals
- `!=` - Not equals
- `in (value1,value2)` - In set
- `notin (value1,value2)` - Not in set
- `label` - Exists
- `!label` - Does not exist

Comma separates AND conditions.

### Patch Types

CLI uses Strategic Merge Patch by default. For other patch types:

```rust
use kube::api::Patch;

// Strategic (default for CLI)
Patch::Strategic(json_value)

// Merge
Patch::Merge(json_value)

// JSON Patch
Patch::Json(json_patch_value)
```

## Debug Logging

Enable detailed logging:

```bash
# Debug level
RUST_LOG=debug cargo run --bin kurusty -- list pods

# Trace level (very verbose)
RUST_LOG=trace cargo test

# Module-specific
RUST_LOG=kurusty_core=debug,kube=info cargo run
```

Logging uses `tracing` and `tracing-subscriber`.

## Version Information

- **Project Version:** 0.1.0
- **Kubernetes API:** v1.31
- **kube crate:** 0.97
- **k8s-openapi:** 0.23
- **tokio:** 1.42
- **clap:** 4.5

Check `Cargo.toml` for complete dependency list.

## Additional Resources

- Main documentation: [README.md](README.md)
- Examples: `crates/kurusty-examples/src/bin/`
- kube-rs docs: <https://docs.rs/kube/>
- k8s-openapi docs: <https://docs.rs/k8s-openapi/>
