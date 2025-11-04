use crate::resource::{ResourceApi, ResourceType};
use anyhow::Result;
use futures::StreamExt;
use kube::runtime::watcher;
use kube::Client;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    namespace: Option<&str>,
    label_selector: Option<String>,
) -> Result<()> {
    let api = ResourceApi::new(client, &resource_type, namespace);

    let mut config = watcher::Config::default();
    if let Some(labels) = label_selector {
        config = config.labels(&labels);
    }

    tracing::info!("Watching {} resources...", resource_type.kind());

    match api {
        ResourceApi::ConfigMap(api) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
        ResourceApi::Pod(api) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
        ResourceApi::Service(api) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
        ResourceApi::Deployment(api) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
        ResourceApi::Secret(api) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
        ResourceApi::Namespace(api) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
        ResourceApi::Dynamic(api, _) => {
            let mut stream = watcher(api, config).boxed();
            while let Some(event) = stream.next().await {
                match event {
                    Ok(watcher::Event::Apply(obj)) => {
                        tracing::info!(
                            "Applied: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Delete(obj)) => {
                        tracing::info!(
                            "Deleted: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::Init) => {
                        tracing::debug!("Init");
                    }
                    Ok(watcher::Event::InitApply(obj)) => {
                        tracing::debug!(
                            "InitApply: {}",
                            obj.metadata.name.as_deref().unwrap_or("unknown")
                        );
                    }
                    Ok(watcher::Event::InitDone) => {
                        tracing::info!("Initial list complete, watching for changes...");
                    }
                    Err(e) => {
                        tracing::error!("Watch error: {}", e);
                    }
                }
            }
        }
    }

    Ok(())
}
