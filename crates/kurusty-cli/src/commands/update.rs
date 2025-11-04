use crate::resource::{ResourceApi, ResourceType};
use anyhow::{anyhow, Result};
use k8s_openapi::api::apps::v1::Deployment;
use k8s_openapi::api::core::v1::{ConfigMap, Namespace, Pod, Secret, Service};
use kube::api::{DynamicObject, PostParams};
use kube::Client;
use std::fs;
use std::path::PathBuf;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    name: String,
    namespace: Option<&str>,
    file_path: Option<PathBuf>,
    data: Option<String>,
) -> Result<()> {
    let content = if let Some(path) = file_path {
        fs::read_to_string(path)?
    } else if let Some(d) = data {
        d
    } else {
        return Err(anyhow!("Either --from-file or --data must be provided"));
    };

    let api = ResourceApi::new(client, &resource_type, namespace);

    match api {
        ResourceApi::ConfigMap(api) => {
            let resource: ConfigMap = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "ConfigMap updated: {}",
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
        ResourceApi::Pod(api) => {
            let resource: Pod = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "Pod updated: {}",
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
        ResourceApi::Service(api) => {
            let resource: Service = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "Service updated: {}",
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
        ResourceApi::Deployment(api) => {
            let resource: Deployment = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "Deployment updated: {}",
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
        ResourceApi::Secret(api) => {
            let resource: Secret = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "Secret updated: {}",
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
        ResourceApi::Namespace(api) => {
            let resource: Namespace = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "Namespace updated: {}",
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
        ResourceApi::Dynamic(api, _) => {
            let resource: DynamicObject = serde_yaml::from_str(&content)?;
            let updated = api.replace(&name, &PostParams::default(), &resource).await?;
            tracing::info!(
                "{} updated: {}",
                resource_type.kind(),
                updated.metadata.name.as_deref().unwrap_or("unknown")
            );
        }
    }

    Ok(())
}
