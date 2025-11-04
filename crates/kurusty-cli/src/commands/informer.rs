use crate::resource::{ResourceApi, ResourceType};
use anyhow::Result;
use k8s_openapi::api::apps::v1::Deployment;
use k8s_openapi::api::core::v1::{ConfigMap, Namespace, Pod, Secret, Service};
use kube::api::DynamicObject;
use kube::Client;
use kurusty_core::informer::Informer;
use std::time::Duration;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    namespace: Option<&str>,
    resync_seconds: u64,
) -> Result<()> {
    let api = ResourceApi::new(client, &resource_type, namespace);

    tracing::info!(
        "Starting informer for {} resources (resync every {}s)...",
        resource_type.kind(),
        resync_seconds
    );

    match api {
        ResourceApi::ConfigMap(api) => {
            let informer = Informer::new()
                .on_add(|cm: &ConfigMap| {
                    tracing::info!(
                        "Added: {}",
                        cm.metadata.name.as_deref().unwrap_or("unknown")
                    );
                })
                .on_update(|old: &ConfigMap, new: &ConfigMap| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|cm: &ConfigMap| {
                    tracing::info!(
                        "Deleted: {}",
                        cm.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
        ResourceApi::Pod(api) => {
            let informer = Informer::new()
                .on_add(|pod: &Pod| {
                    tracing::info!(
                        "Added: {}",
                        pod.metadata.name.as_deref().unwrap_or("unknown")
                    );
                })
                .on_update(|old: &Pod, new: &Pod| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|pod: &Pod| {
                    tracing::info!(
                        "Deleted: {}",
                        pod.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
        ResourceApi::Service(api) => {
            let informer = Informer::new()
                .on_add(|svc: &Service| {
                    tracing::info!(
                        "Added: {}",
                        svc.metadata.name.as_deref().unwrap_or("unknown")
                    );
                })
                .on_update(|old: &Service, new: &Service| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|svc: &Service| {
                    tracing::info!(
                        "Deleted: {}",
                        svc.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
        ResourceApi::Deployment(api) => {
            let informer = Informer::new()
                .on_add(|deploy: &Deployment| {
                    tracing::info!(
                        "Added: {}",
                        deploy.metadata.name.as_deref().unwrap_or("unknown")
                    );
                })
                .on_update(|old: &Deployment, new: &Deployment| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|deploy: &Deployment| {
                    tracing::info!(
                        "Deleted: {}",
                        deploy.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
        ResourceApi::Secret(api) => {
            let informer = Informer::new()
                .on_add(|secret: &Secret| {
                    tracing::info!(
                        "Added: {}",
                        secret.metadata.name.as_deref().unwrap_or("unknown")
                    );
                })
                .on_update(|old: &Secret, new: &Secret| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|secret: &Secret| {
                    tracing::info!(
                        "Deleted: {}",
                        secret.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
        ResourceApi::Namespace(api) => {
            let informer = Informer::new()
                .on_add(|ns: &Namespace| {
                    tracing::info!("Added: {}", ns.metadata.name.as_deref().unwrap_or("unknown"));
                })
                .on_update(|old: &Namespace, new: &Namespace| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|ns: &Namespace| {
                    tracing::info!(
                        "Deleted: {}",
                        ns.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
        ResourceApi::Dynamic(api, _) => {
            let informer = Informer::new()
                .on_add(|obj: &DynamicObject| {
                    tracing::info!(
                        "Added: {}",
                        obj.metadata.name.as_deref().unwrap_or("unknown")
                    );
                })
                .on_update(|old: &DynamicObject, new: &DynamicObject| {
                    tracing::info!(
                        "Updated: {} (rv: {} -> {})",
                        new.metadata.name.as_deref().unwrap_or("unknown"),
                        old.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown"),
                        new.metadata
                            .resource_version
                            .as_deref()
                            .unwrap_or("unknown")
                    );
                })
                .on_delete(|obj: &DynamicObject| {
                    tracing::info!(
                        "Deleted: {}",
                        obj.metadata.name.as_deref().unwrap_or("unknown")
                    );
                });

            informer.run(api, Duration::from_secs(resync_seconds)).await?;
        }
    }

    Ok(())
}
