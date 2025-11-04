use kube::config::Kubeconfig;
use kurusty_core::{create_client_with_context, Result};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let context_name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| {
            eprintln!("Usage: cargo run --bin kubeconfig_overridden_context <context-name>");
            std::process::exit(1);
        });

    tracing::info!("Overriding context to: {}", context_name);

    let kubeconfig = Kubeconfig::read()?;
    let available_contexts: Vec<String> = kubeconfig
        .contexts
        .iter()
        .map(|c| c.name.clone())
        .collect();

    if !available_contexts.contains(&context_name) {
        tracing::error!("Context '{}' not found in kubeconfig", context_name);
        tracing::info!("Available contexts: {:?}", available_contexts);
        return Err(kurusty_core::KurustyError::Config(format!(
            "Context '{}' not found",
            context_name
        )));
    }

    let client = create_client_with_context(&context_name).await?;

    tracing::info!("Successfully created client with context: {}", context_name);

    let server_version = client.apiserver_version().await?;
    tracing::info!(
        "Connected to Kubernetes cluster version: {}.{}",
        server_version.major,
        server_version.minor
    );

    Ok(())
}
