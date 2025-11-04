use futures::StreamExt;
use k8s_openapi::api::core::v1::ConfigMap;
use kube::runtime::watcher;
use kube::Api;
use kurusty_core::{create_client, Result};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let namespace = "default";
    let api: Api<ConfigMap> = Api::namespaced(client, namespace);

    let watcher_config = watcher::Config::default().labels("app=myapp");

    tracing::info!("Starting watcher for ConfigMaps with label app=myapp");

    let mut watcher_stream = watcher(api, watcher_config).boxed();

    while let Some(event) = watcher_stream.next().await {
        match event? {
            watcher::Event::Apply(cm) => {
                tracing::info!(
                    "Applied: {}",
                    cm.metadata.name.unwrap_or_else(|| "unknown".to_string())
                );
            }
            watcher::Event::Delete(cm) => {
                tracing::info!(
                    "Deleted: {}",
                    cm.metadata.name.unwrap_or_else(|| "unknown".to_string())
                );
            }
            watcher::Event::Init => {
                tracing::info!("Watcher initialization started");
            }
            watcher::Event::InitApply(cm) => {
                tracing::info!(
                    "InitApply: {}",
                    cm.metadata.name.unwrap_or_else(|| "unknown".to_string())
                );
            }
            watcher::Event::InitDone => {
                tracing::info!("Watcher initialization complete");
            }
        }
    }

    Ok(())
}
