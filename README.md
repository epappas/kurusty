# Kurusty - Kubernetes CLI & SDK for Rust

A modular Kubernetes client library and CLI tool for Rust, providing idiomatic Rust APIs for managing Kubernetes resources.

## Project Structure

```
kurusty/
├── crates/
│   ├── kurusty-core/      # Core library with client, informer, workqueue
│   ├── kurusty-cli/       # CLI application
│   └── kurusty-examples/  # Example programs
```

## Features

- **Kubernetes Client**: Type-safe async client for Kubernetes resources
- **Configuration Management**: Support for kubeconfig, multiple contexts, and in-cluster config
- **Advanced Patterns**:
  - **Informer**: Cache and watch resources with event handlers
  - **Work Queue**: Rate-limited work queue with retry logic
  - **Selectors**: Label and field selector parsing and matching
- **Serialization**: JSON/YAML serialization for Kubernetes resources
- **CLI Tool**: Command-line interface for common Kubernetes operations

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
kurusty-core = { path = "crates/kurusty-core" }
```

### Building from Source

#### Linux (Docker-based build)

Requires Docker to be installed. Builds a Linux binary using a containerized build environment with Rust nightly:

```bash
scripts/build.sh              # Release build (17MB binary)
scripts/build.sh --debug      # Debug build (151MB with debug symbols)
```

The binary will be available at `./build/kurusty`.

**Requirements:**
- Docker daemon running
- Internet connection for downloading Rust nightly image
- ~2GB disk space for Docker images

#### macOS ARM64 (Native build)

Requires Rust toolchain to be installed. Builds natively for Apple Silicon (aarch64-apple-darwin target):

```bash
scripts/build-arm64.sh         # Release build
scripts/build-arm64.sh --debug # Debug build
```

The binary will be available at `./build/kurusty`.

**Requirements:**
- Rust 1.70+ toolchain installed
- macOS on Apple Silicon (M1/M2/M3)
- Script automatically installs aarch64-apple-darwin target if needed

## Usage

### Basic CRUD Operations

```rust
use kurusty_core::{create_client, Result};
use kube::Api;
use k8s_openapi::api::core::v1::ConfigMap;

#[tokio::main]
async fn main() -> Result<()> {
    let client = create_client().await?;
    let api: Api<ConfigMap> = Api::namespaced(client, "default");

    // List ConfigMaps
    let list = api.list(&Default::default()).await?;

    Ok(())
}
```

### Using Informer

```rust
use kurusty_core::informer::Informer;
use std::time::Duration;

let informer = Informer::new()
    .on_add(|cm| println!("Added: {:?}", cm.metadata.name))
    .on_update(|old, new| println!("Updated"))
    .on_delete(|cm| println!("Deleted"));

informer.run(api, Duration::from_secs(5)).await?;
```

### Label Selectors

```rust
use kurusty_core::selectors::LabelSelector;

let selector = LabelSelector::parse("app=myapp,env in (prod,staging)")?;
let matches = selector.matches(&labels);
```

## API Reference

### Client Creation

```rust
use kurusty_core::{create_client, create_client_with_context,
                   create_client_with_options, Result};

// Automatic configuration (kubeconfig or in-cluster)
let client = create_client().await?;

// Specific context from kubeconfig
let client = create_client_with_context("prod-cluster").await?;

// Custom kubeconfig path and context
let client = create_client_with_options(
    Some(Path::new("/path/to/kubeconfig")),
    Some("my-context")
).await?;
```

### Resource Operations

Generic CRUD operations work with any Kubernetes resource type:

```rust
use kurusty_core::{create_resource, get_resource, list_resources,
                   update_resource, delete_resource, patch_resource};
use kube::{Api, api::ListParams};
use k8s_openapi::api::core::v1::Pod;

let client = create_client().await?;
let api: Api<Pod> = Api::namespaced(client, "default");

// Create
let pod = /* ... */;
let created = create_resource(&api, &pod).await?;

// Get
let fetched = get_resource(&api, "my-pod").await?;

// List with filtering
let list_params = ListParams::default()
    .labels("app=myapp")
    .fields("status.phase=Running");
let pods = list_resources(&api, &list_params).await?;

// Update
let mut updated = fetched.clone();
// modify updated...
update_resource(&api, "my-pod", &updated).await?;

// Delete
delete_resource(&api, "my-pod").await?;

// Patch
use kube::api::{Patch, PatchParams};
let patch = serde_json::json!({"spec": {"replicas": 3}});
patch_resource(&api, "my-deployment",
               &Patch::Strategic(patch), &PatchParams::default()).await?;
```

### Error Handling

The `KurustyError` enum provides detailed error types with helper methods:

```rust
use kurusty_core::{KurustyError, Result};

match get_resource(&api, "my-pod").await {
    Ok(pod) => { /* process pod */ },
    Err(e) if e.is_not_found() => {
        println!("Pod not found, creating new one");
        // create new pod
    },
    Err(e) if e.is_conflict() => {
        println!("Conflict detected, retrying...");
        // retry operation
    },
    Err(e) if e.is_already_exists() => {
        println!("Resource already exists");
        // handle duplicate
    },
    Err(e) => return Err(e),
}
```

**Available Error Types:**
- `NotFound` - Resource doesn't exist (404)
- `AlreadyExists` - Resource already exists (422)
- `Conflict` - Update conflict (409)
- `Serialization` - JSON/YAML serialization errors
- `Config` - Configuration errors
- `ChannelSend` - Async channel errors
- `Kube` - General kube-rs errors

### Retry Mechanism

Automatic retry with exponential backoff for conflict errors:

```rust
use kurusty_core::retry_on_conflict;

retry_on_conflict(|| async {
    let resource = get_resource(&api, "my-config").await?;
    // modify resource...
    update_resource(&api, "my-config", &resource).await
}).await?;
```

### WorkQueue

Rate-limited work queue with automatic retries:

```rust
use kurusty_core::workqueue::WorkQueue;
use std::time::Duration;

let queue = WorkQueue::new(
    Duration::from_millis(100),  // base delay
    Duration::from_secs(60),     // max delay
    5                            // max retries
);

// Add items
queue.add("item1".to_string()).await;
queue.add_rate_limited("item2".to_string(), Duration::from_secs(5)).await;

// Process items
while let Some(item) = queue.get().await {
    match process_item(&item).await {
        Ok(_) => queue.done(item).await,
        Err(_) => {
            if !queue.requeue(item.clone()).await {
                println!("Max retries exceeded for {}", item);
            }
        }
    }
}
```

### Informer

Efficient resource watching with local caching:

```rust
use kurusty_core::informer::Informer;
use std::time::Duration;

let informer = Informer::new()
    .on_add(|pod: &Pod| {
        println!("Pod added: {:?}", pod.metadata.name);
    })
    .on_update(|old: &Pod, new: &Pod| {
        println!("Pod updated: {:?}", new.metadata.name);
    })
    .on_delete(|pod: &Pod| {
        println!("Pod deleted: {:?}", pod.metadata.name);
    });

// Run with 30 second resync interval
informer.run(api, Duration::from_secs(30)).await?;

// Access cached items
let cached_pods = informer.list();
```

### Selectors

Label and field selector parsing:

```rust
use kurusty_core::selectors::{LabelSelector, FieldSelector};

// Label selectors
let label_sel = LabelSelector::parse("app=myapp,env in (prod,staging),tier!=cache")?;
if label_sel.matches(&resource_labels) {
    println!("Resource matches label selector");
}

// Supported operators: =, ==, !=, in, notin, exists, !
let exists_sel = LabelSelector::parse("app,!legacy")?;

// Field selectors
let field_sel = FieldSelector::parse("metadata.name=my-pod,status.phase=Running")?;
```

## CLI Usage

The `kurusty` CLI provides a unified interface to all Kubernetes operations. All 25 example patterns are available as CLI commands.

### Installation

Build the CLI using the automated build scripts:

```bash
# Linux (Docker-based)
scripts/build.sh
./build/kurusty --help

# macOS ARM64 (Native)
scripts/build-arm64.sh
./build/kurusty --help
```

Or build and install manually with cargo:

```bash
cargo build --release
cargo install --path crates/kurusty-cli
```

Or run directly from source:

```bash
cargo run --bin kurusty -- [COMMAND]
```

### Global Flags

```bash
--kubeconfig <PATH>       # Path to kubeconfig file
--context <CONTEXT>       # Kubernetes context to use
-n, --namespace <NS>      # Namespace (default: default)
-A, --all-namespaces      # List resources across all namespaces
```

### Available Commands

#### Resource Operations

**GET** - Get a single resource or all resources:

```bash
# Get a specific resource
kurusty get pod my-pod
kurusty get configmap my-config -o json
kurusty get deployment my-app --show-labels

# Get all common resources (pods, services, deployments, configmaps, secrets)
kurusty get all
kurusty get all -n kube-system
kurusty get all -A                    # All resources across all namespaces
kurusty get all -l app=myapp          # Filter by labels
kurusty get all -o json               # JSON output
```

**LIST** - List resources with filtering:

```bash
kurusty list pods
kurusty list configmaps -l app=myapp
kurusty list services --field-selector metadata.name=my-service
kurusty list pods -o wide --show-labels

# List all common resources (same as 'get all')
kurusty list all
kurusty list all -A                   # All namespaces
kurusty list all -l app=myapp         # Filter by labels
kurusty list all --field-selector metadata.name=my-resource
```

**CREATE** - Create resources:

```bash
kurusty create configmap --from-file configmap.yaml
kurusty create pod --data '{"apiVersion":"v1","kind":"Pod",...}'
```

**UPDATE** - Update existing resources:

```bash
kurusty update configmap my-config --from-file updated-config.yaml
```

**DELETE** - Delete resources:

```bash
kurusty delete pod my-pod
kurusty delete service my-service
```

**PATCH** - Patch resources:

```bash
kurusty patch pod my-pod --patch '{"spec":{"containers":[...]}}'
kurusty patch add-ephemeral-container my-pod --container-name debug --image busybox
```

#### Real-time Operations

**WATCH** - Watch for resource changes:

```bash
kurusty watch pods
kurusty watch configmaps -l app=myapp
```

**INFORMER** - Run informer with caching:

```bash
kurusty informer pods
kurusty informer configmaps --resync-seconds 60
```

#### Context Management

**CONTEXT** - Manage kubeconfig contexts:

```bash
kurusty context list              # List all contexts
kurusty context current           # Show current context
kurusty context use my-context    # Switch context (informational)
```

#### Format Conversion

**CONVERT** - Convert between JSON and YAML:

```bash
kurusty convert json-to-yaml -f resource.json
kurusty convert yaml-to-json -f resource.yaml
echo '{"key":"value"}' | kurusty convert json-to-yaml
```

### Output Formats

The CLI supports multiple output formats via the `-o/--output` flag:

- `yaml` or `yml` (default for get) - YAML format
- `json` - JSON format
- `table` (default for list) - Human-readable table with columns: NAME, AGE
- `name` - Resource names only (one per line)
- `wide` - Table with additional columns: NAME, AGE, LABELS

### Resource Type Aliases

Short forms for common resource types:

- `cm` = configmap
- `po` = pod
- `svc` = service
- `deploy` = deployment
- `ns` = namespace

Example: `kurusty get cm my-config` is equivalent to `kurusty get configmap my-config`

### Examples

List all resources in the current namespace:

```bash
kurusty get all
```

List all resources across all namespaces:

```bash
kurusty get all -A
```

List all resources in a specific namespace:

```bash
kurusty get all -n kube-system
kurusty list all -n kube-system      # Same as 'get all'
```

List all pods in the current namespace:

```bash
kurusty list pods
```

List all resources with label filtering:

```bash
kurusty list all -l app=frontend
```

Get a specific ConfigMap in JSON format:

```bash
kurusty get configmap my-config -o json
```

Watch for changes to pods with a specific label:

```bash
kurusty watch pods -l app=frontend
```

List all contexts and switch to a different one:

```bash
kurusty context list
kurusty --context=prod-cluster list pods
```

Create a resource from a file:

```bash
kurusty create deployment --from-file deployment.yaml
```

## Advanced Usage

### Field Selectors

Filter resources by field values using `--field-selector`:

```bash
# Filter by single field
kurusty list pods --field-selector status.phase=Running

# Filter by metadata
kurusty list pods --field-selector metadata.name=my-pod

# Multiple field selectors (comma-separated)
kurusty list services --field-selector metadata.namespace=default,metadata.name=my-service
```

### Combining Filters

Use label and field selectors together for powerful filtering:

```bash
# Pods with specific label AND status
kurusty list pods -l app=frontend --field-selector status.phase=Running

# All resources with labels across all namespaces
kurusty list all -A -l environment=production

# Filter and output as JSON
kurusty list pods -l tier=backend --field-selector status.phase=Running -o json
```

### Working with Dynamic Resources

Kurusty supports any Kubernetes resource type, including Custom Resources:

```bash
# Custom Resource Definitions
kurusty get customresourcedefinitions
kurusty get crd  # using alias

# Custom Resources (if CRDs are installed)
kurusty get certificaterequests -n cert-manager
kurusty list ingressroutes -n traefik

# Any resource type in any API group
kurusty get apiservices
kurusty get clusterroles
```

### Strategic Merge Patching

All patch operations use strategic merge patch by default, which is aware of Kubernetes resource schemas:

```bash
# Update deployment replicas
kurusty patch deployment my-app --patch '{"spec":{"replicas":5}}'

# Add labels to a resource
kurusty patch pod my-pod --patch '{"metadata":{"labels":{"version":"v2"}}}'

# Update container image
kurusty patch deployment my-app --patch '{"spec":{"template":{"spec":{"containers":[{"name":"app","image":"myapp:v2"}]}}}}'
```

### Ephemeral Containers for Debugging

Add a debug container to a running pod without restarting it:

```bash
# Add busybox container for debugging
kurusty patch add-ephemeral-container my-pod --container-name debugger --image busybox

# Add container with specific shell
kurusty patch add-ephemeral-container my-pod --container-name debug --image alpine

# Then exec into the ephemeral container with kubectl
kubectl exec -it my-pod -c debugger -- sh
```

### Working with Multiple Contexts

Switch between clusters easily:

```bash
# List available contexts
kurusty context list

# Show current context
kurusty context current

# Use different context for a single command
kurusty --context=staging list pods
kurusty --context=production get all -n kube-system

# Use custom kubeconfig file
kurusty --kubeconfig=./my-kubeconfig.yaml get pods
```

### Debugging and Logging

Enable detailed logging for troubleshooting:

```bash
# Set log level with environment variable
RUST_LOG=debug kurusty list pods

# Different log levels
RUST_LOG=trace kurusty get pod my-pod  # Very verbose
RUST_LOG=info kurusty list all         # Informational
RUST_LOG=warn kurusty delete pod test  # Warnings only
```

## Standalone Examples

All 25 example programs are available in `crates/kurusty-examples/src/bin/`. Run any example with:

```bash
cargo run --bin <example-name>
```

### CRUD Operations (3 examples)

```bash
cargo run --bin crud_typed_simple          # Basic CRUD with typed API
cargo run --bin crud_dynamic_simple        # CRUD with dynamic client
cargo run --bin list_typed_simple          # List with label filtering
```

### Watch & Informer Patterns (3 examples)

```bash
cargo run --bin watch_typed_simple         # Basic watch pattern
cargo run --bin informer_typed_simple      # Informer with typed API
cargo run --bin informer_dynamic_simple    # Informer with dynamic client
```

### Kubeconfig Management (5 examples)

```bash
cargo run --bin kubeconfig_default_context    # Use default context
cargo run --bin kubeconfig_from_yaml          # Parse kubeconfig from YAML
cargo run --bin kubeconfig_list_contexts      # List all available contexts
cargo run --bin kubeconfig_overridden_context # Override context
cargo run --bin cli_runtime_flags             # Parse CLI flags for context
```

### Serialization (4 examples)

```bash
cargo run --bin serialize_typed_json          # JSON serialization (typed)
cargo run --bin serialize_typed_yaml          # YAML serialization (typed)
cargo run --bin serialize_unstructured_json   # JSON (unstructured)
cargo run --bin serialize_unstructured_yaml   # YAML (unstructured)
```

### Selectors (2 examples)

```bash
cargo run --bin label_selectors            # Label selector matching
cargo run --bin field_selectors            # Field selector filtering
```

### CLI Runtime Patterns (3 examples)

```bash
cargo run --bin cli_runtime_printers -- -n default pod  # Multiple output formats
cargo run --bin cli_runtime_resources_from_cluster -- configmap -n default
cargo run --bin cli_runtime_resources_from_file -- -f resource.yaml
```

### Advanced Patterns (5 examples)

```bash
cargo run --bin error_handling             # Comprehensive error handling
cargo run --bin retry_on_conflict          # Retry with exponential backoff
cargo run --bin workqueue                  # Rate-limited work queue
cargo run --bin convert_unstructured_typed # Convert between typed/untyped
cargo run --bin patch_add_ephemeral_container -- <pod-name>  # Strategic patch
```

## Development

Build the project:

```bash
cargo build --all
```

Run tests:

```bash
cargo test --all
```

## Requirements

- Rust 1.70+
- Access to a Kubernetes cluster (kubeconfig)
- For testing: kubectl configured with cluster access
- For builds: Docker (Linux) or Rust toolchain (macOS)

## Performance

### Informer Pattern

The informer pattern provides efficient resource watching with local caching:

**Benefits:**
- Reduces API server load by caching resources locally
- Provides instant local lookups without API calls
- Automatic resync to ensure consistency with cluster state
- Event handlers for add/update/delete operations
- Thread-safe cache with Arc/RwLock

**Default resync interval:** 30 seconds (configurable with `--resync-seconds` flag)

```bash
# CLI usage with custom resync
kurusty informer pods --resync-seconds 60
```

### Watch vs Informer

**watch:**
- Direct streaming of events from API server
- No local caching
- Lower memory usage
- Best for short-term monitoring or one-time operations

**informer:**
- Cached watch with event handlers
- Local cache for instant lookups
- Higher memory usage (stores all resources)
- Best for long-running operations and controllers

```bash
# Watch - streams events in real-time
kurusty watch pods -l app=myapp

# Informer - caches resources and shows events
kurusty informer pods
```

## Troubleshooting

### Connection Issues

**Error: "Unable to infer config"**

Solution:
- Ensure `KUBECONFIG` environment variable is set, or
- Ensure `~/.kube/config` exists, or
- Use `--kubeconfig` flag to specify path explicitly

```bash
export KUBECONFIG=~/.kube/config
# or
kurusty --kubeconfig=/path/to/config list pods
```

**Error: "Context not found: my-context"**

Solution:
- List available contexts: `kurusty context list`
- Verify context name spelling
- Ensure kubeconfig file contains the context

**Error: "Connection refused" or "Unable to connect"**

Solution:
- Verify cluster is running: `kubectl cluster-info`
- Check kubeconfig points to correct cluster
- Verify network connectivity to cluster
- Check if VPN is required and connected

### Build Issues

**Docker build fails on Linux**

Solution:
- Ensure Docker daemon is running: `systemctl status docker`
- Check Docker permissions (may need to add user to docker group)
- Verify internet connection for downloading images
- Free up disk space if needed

```bash
# Check Docker status
docker info

# Add user to docker group
sudo usermod -aG docker $USER
newgrp docker
```

**ARM64 build fails on macOS**

Solution:
- Ensure Rust toolchain is installed: `rustc --version`
- Script automatically installs target, but you can do it manually:
  ```bash
  rustup target add aarch64-apple-darwin
  ```
- Ensure Xcode command line tools are installed:
  ```bash
  xcode-select --install
  ```

**Error: "feature `edition2024` is required"**

Solution:
- This is expected for Docker builds - the Dockerfile uses Rust nightly
- For local builds, update Rust: `rustup update`
- Or use nightly: `rustup default nightly`

### Resource Not Found Errors

**Error: "Pod 'my-pod' not found" (404)**

Possible causes:
- Wrong namespace (use `-n` flag or `-A` for all namespaces)
- Resource doesn't exist (verify with list command)
- Wrong resource type name (check spelling)
- Resource was recently deleted (check with `kurusty list pods`)

```bash
# Check all namespaces
kurusty get pod my-pod -A

# List to see what exists
kurusty list pods
```

### Permission Errors

**Error: "Forbidden: User cannot list resource"**

Solution:
- Verify RBAC permissions: `kubectl auth can-i list pods`
- Check service account permissions
- Verify user/context has appropriate roles
- Contact cluster administrator if needed

### Debugging

Enable detailed logging for troubleshooting:

```bash
# Debug level logging
RUST_LOG=debug kurusty list pods

# Trace level (very verbose)
RUST_LOG=trace kurusty get pod my-pod

# Module-specific logging
RUST_LOG=kurusty_core=debug,kube=info kurusty list all
```

## FAQ

**Q: How do I switch between Kubernetes clusters?**

A: Use the `--context` flag to specify a different context from your kubeconfig:
```bash
kurusty --context=prod-cluster list pods
kurusty --context=staging get all
```

Or set a different kubeconfig file:
```bash
kurusty --kubeconfig=./other-config.yaml list pods
export KUBECONFIG=./other-config.yaml  # For all commands
```

**Q: What Kubernetes versions are supported?**

A: Kurusty is built against Kubernetes API v1.31 using k8s-openapi, but works with most modern Kubernetes versions (1.25+). The client uses the Kubernetes API and is generally backward and forward compatible within the same major version.

**Q: Can I use kurusty with multiple namespaces?**

A: Yes, use the `-A` or `--all-namespaces` flag to list resources across all namespaces:
```bash
kurusty get all -A
kurusty list pods --all-namespaces -l app=myapp
```

**Q: Does kurusty support custom resources?**

A: Yes, kurusty can work with any Kubernetes resource type, including Custom Resource Definitions (CRDs):
```bash
kurusty get customresourcedefinitions
kurusty list certificaterequests -n cert-manager
```

**Q: What's the difference between 'get all' and 'list all'?**

A: They are equivalent - both commands list all common resources (pods, services, deployments, configmaps, secrets) in the specified namespace or across all namespaces.

**Q: How do I debug connection issues?**

A: Enable debug logging and verify your configuration:
```bash
RUST_LOG=debug kurusty list pods
kurusty context current  # Check which context is active
kubectl cluster-info     # Verify cluster is accessible
```

**Q: Can I use kurusty in CI/CD pipelines?**

A: Yes, kurusty works well in automated environments:
```bash
# Use specific kubeconfig
kurusty --kubeconfig=/path/to/config --context=ci get pods -o json

# Check resource exists (exit code 0 if found)
kurusty get pod my-pod -n default

# Create resources from files
kurusty create deployment --from-file deployment.yaml
```

**Q: How do I contribute to kurusty?**

A: See the Contributing section below. Contributions should:
- Follow existing code style
- Include tests
- Compile without warnings
- Maintain SOLID principles

**Q: Is kurusty production-ready?**

A: Yes, kurusty is built with production-ready code following SOLID principles. It has no TODOs, mocks, or placeholders. However, as with any tool, test thoroughly in your environment before using in production.

## Architecture

### kurusty-core

Core library providing:

- `client.rs`: Basic CRUD operations
- `config.rs`: Kubeconfig management and client initialization
- `error.rs`: Unified error handling
- `informer.rs`: Resource caching with event handlers
- `workqueue.rs`: Rate-limited work queue
- `selectors.rs`: Label/field selector parsing
- `serialization.rs`: JSON/YAML conversion utilities

### kurusty-cli

Unified command-line interface built with clap, supporting:

- **Resource operations**: get, list, create, update, delete, patch
- **Real-time operations**: watch, informer
- **Context management**: list, current, use
- **Format conversion**: json-to-yaml, yaml-to-json
- **Multiple output formats**: yaml, json, table, name, wide
- **Filtering**: label selectors and field selectors
- **Flexible configuration**: --kubeconfig, --context, --namespace flags
- **Support for multiple resource types**: ConfigMap, Pod, Service, Deployment, Secret, Namespace, and dynamic resources

## Design Principles

- **Production-ready**: No TODOs, mocks, or placeholders
- **SOLID principles**: Clean, modular, maintainable code
- **Fail-fast**: Early error detection and return
- **Leverage existing crates**: Built on kube-rs ecosystem
- **Type-safe**: Full type safety with Rust's type system

## License

MIT

## Contributing

Contributions welcome! Please ensure:

- Code compiles without warnings
- Tests pass
- Follows existing code style
- No unsafe code without justification

## Credits

Built with:

- [kube-rs](https://github.com/kube-rs/kube) - Kubernetes client library
- [k8s-openapi](https://github.com/Arnavion/k8s-openapi) - Kubernetes API types
- [tokio](https://tokio.rs/) - Async runtime
- [clap](https://github.com/clap-rs/clap) - CLI framework
