use kube::config::Kubeconfig;
use kurusty_core::{create_client, Result};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    tracing::info!("Loading kubeconfig with default context");

    let client = create_client().await?;

    tracing::info!("Successfully created client");

    let kubeconfig = Kubeconfig::read()?;
    if let Some(current_context) = kubeconfig.current_context {
        tracing::info!("Current context: {}", current_context);
    }

    let server_version = client.apiserver_version().await?;
    tracing::info!(
        "Connected to Kubernetes cluster version: {}.{}",
        server_version.major,
        server_version.minor
    );

    Ok(())
}
