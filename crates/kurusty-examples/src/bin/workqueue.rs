use k8s_openapi::api::core::v1::ConfigMap;
use kube::api::Api;
use kube::ResourceExt;
use kurusty_core::informer::Informer;
use kurusty_core::workqueue::WorkQueue;
use kurusty_core::{create_client, Result};
use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let api: Api<ConfigMap> = Api::namespaced(client, "default");

    tracing::info!("Starting work queue with informer");

    let mut queue = WorkQueue::new(5);

    let queue_clone = queue.clone();
    let api_clone = api.clone();

    tokio::spawn(async move {
        let informer = Informer::new()
            .on_add(move |cm: &ConfigMap| {
                let key = cm.name_any();
                tracing::info!("Informer: ADD {}", key);
                if let Err(e) = queue_clone.add(key) {
                    tracing::error!("Failed to add to queue: {}", e);
                }
            })
            .on_update(move |_old: &ConfigMap, new: &ConfigMap| {
                let key = new.name_any();
                tracing::info!("Informer: UPDATE {}", key);
            })
            .on_delete(move |cm: &ConfigMap| {
                let key = cm.name_any();
                tracing::info!("Informer: DELETE {}", key);
            });

        let resync_period = Duration::from_secs(30);

        if let Err(e) = informer.run(api_clone, resync_period).await {
            tracing::error!("Informer error: {}", e);
        }
    });

    tokio::time::sleep(Duration::from_secs(2)).await;

    tracing::info!("Starting 3 workers");

    let api_for_handler = Arc::new(api);

    let handler = move |key: String| {
        let api = Arc::clone(&api_for_handler);
        async move {
            tracing::info!("Processing: {}", key);

            match api.get(&key).await {
                Ok(cm) => {
                    tracing::info!(
                        "  Successfully processed ConfigMap: {} (keys: {})",
                        key,
                        cm.data.as_ref().map(|d| d.len()).unwrap_or(0)
                    );
                    Ok(())
                }
                Err(e) => {
                    if e.to_string().contains("NotFound") {
                        tracing::warn!("  ConfigMap {} not found (may have been deleted)", key);
                        Ok(())
                    } else {
                        tracing::error!("  Error processing {}: {}", key, e);
                        Err(kurusty_core::KurustyError::from(e))
                    }
                }
            }
        }
    };

    tracing::info!("Queue is running. Press Ctrl+C to stop.");
    tracing::info!("Create/update/delete ConfigMaps in the 'default' namespace to see the queue in action.");

    if let Err(e) = queue.run_workers(3, handler).await {
        tracing::error!("Work queue error: {}", e);
    }

    Ok(())
}
