use kube::config::Kubeconfig;
use kurusty_core::Result;

const SAMPLE_KUBECONFIG: &str = r#"
apiVersion: v1
kind: Config
clusters:
- cluster:
    server: https://example.com:6443
  name: example-cluster
contexts:
- context:
    cluster: example-cluster
    user: example-user
  name: example-context
current-context: example-context
users:
- name: example-user
  user:
    token: example-token
"#;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    tracing::info!("Loading kubeconfig from YAML string");

    let kubeconfig: Kubeconfig = serde_yaml::from_str(SAMPLE_KUBECONFIG)?;

    tracing::info!("Parsed kubeconfig successfully");
    tracing::info!("  Clusters: {}", kubeconfig.clusters.len());
    tracing::info!("  Contexts: {}", kubeconfig.contexts.len());
    tracing::info!("  Users: {}", kubeconfig.auth_infos.len());

    if let Some(current_ctx) = &kubeconfig.current_context {
        tracing::info!("  Current context: {}", current_ctx);
    }

    for cluster in &kubeconfig.clusters {
        tracing::info!("  Cluster '{}': {}", cluster.name, cluster.cluster.as_ref().map(|c| c.server.as_deref().unwrap_or("")).unwrap_or(""));
    }

    tracing::info!(
        "Note: This example demonstrates parsing. To use this config, you would call:"
    );
    tracing::info!("  Config::from_custom_kubeconfig(kubeconfig, &Default::default()).await");

    Ok(())
}
