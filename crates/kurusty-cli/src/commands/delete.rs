use crate::resource::{ResourceApi, ResourceType};
use anyhow::Result;
use kube::api::DeleteParams;
use kube::Client;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    name: String,
    namespace: Option<&str>,
) -> Result<()> {
    let api = ResourceApi::new(client, &resource_type, namespace);

    match api {
        ResourceApi::ConfigMap(api) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("ConfigMap deleted: {}", name);
        }
        ResourceApi::Pod(api) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("Pod deleted: {}", name);
        }
        ResourceApi::Service(api) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("Service deleted: {}", name);
        }
        ResourceApi::Deployment(api) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("Deployment deleted: {}", name);
        }
        ResourceApi::Secret(api) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("Secret deleted: {}", name);
        }
        ResourceApi::Namespace(api) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("Namespace deleted: {}", name);
        }
        ResourceApi::Dynamic(api, _) => {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("{} deleted: {}", resource_type.kind(), name);
        }
    }

    Ok(())
}
