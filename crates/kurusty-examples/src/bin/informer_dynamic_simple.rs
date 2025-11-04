use kube::api::{Api, DynamicObject};
use kube::discovery::ApiResource;
use kube::ResourceExt;
use kurusty_core::informer::Informer;
use kurusty_core::{create_client, Result};
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;

    let api_resource = ApiResource {
        group: "".to_string(),
        version: "v1".to_string(),
        api_version: "v1".to_string(),
        kind: "ConfigMap".to_string(),
        plural: "configmaps".to_string(),
    };

    let api: Api<DynamicObject> = Api::namespaced_with(client, "default", &api_resource);

    tracing::info!("Starting dynamic informer for ConfigMaps");

    let informer = Informer::new()
        .on_add(|obj: &DynamicObject| {
            tracing::info!("ADD: {}", obj.name_any());
        })
        .on_update(|old: &DynamicObject, new: &DynamicObject| {
            tracing::info!(
                "UPDATE: {} (generation: {:?} -> {:?})",
                new.name_any(),
                old.metadata.generation,
                new.metadata.generation
            );
        })
        .on_delete(|obj: &DynamicObject| {
            tracing::info!("DELETE: {}", obj.name_any());
        });

    let resync_period = Duration::from_secs(30);
    informer.run(api, resync_period).await?;

    Ok(())
}
