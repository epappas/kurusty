use k8s_openapi::api::core::v1::ConfigMap;
use kube::Api;
use kurusty_core::informer::Informer;
use kurusty_core::{create_client, Result};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let namespace = "default";
    let api: Api<ConfigMap> = Api::namespaced(client, namespace);

    tracing::info!("Starting informer for ConfigMaps");

    let informer = Informer::new()
        .on_add(|cm: &ConfigMap| {
            tracing::info!(
                "ADD: {}",
                cm.metadata.name.as_ref().unwrap_or(&"unknown".to_string())
            );
        })
        .on_update(|old: &ConfigMap, new: &ConfigMap| {
            tracing::info!(
                "UPDATE: {} -> {}",
                old.metadata.name.as_ref().unwrap_or(&"unknown".to_string()),
                new.metadata.name.as_ref().unwrap_or(&"unknown".to_string())
            );
        })
        .on_delete(|cm: &ConfigMap| {
            tracing::info!(
                "DELETE: {}",
                cm.metadata.name.as_ref().unwrap_or(&"unknown".to_string())
            );
        });

    let resync_period = Duration::from_secs(5);
    informer.run(api, resync_period).await?;

    Ok(())
}
