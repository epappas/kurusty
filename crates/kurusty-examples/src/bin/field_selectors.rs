use k8s_openapi::api::core::v1::Pod;
use kube::api::ListParams;
use kube::Api;
use kurusty_core::selectors::FieldSelector;
use kurusty_core::{create_client, Result};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let pods: Api<Pod> = Api::namespaced(client, "default");

    tracing::info!("Testing field selectors (server-side)");

    tracing::info!("\n1. Field selector: metadata.name=my-pod");
    let lp = ListParams::default().fields("metadata.name=my-pod");
    match pods.list(&lp).await {
        Ok(list) => {
            tracing::info!("Found {} pods", list.items.len());
        }
        Err(e) => {
            tracing::warn!("Field selector failed (expected if pod doesn't exist): {}", e);
        }
    }

    tracing::info!("\n2. Field selector: status.phase=Running");
    let lp = ListParams::default().fields("status.phase=Running");
    match pods.list(&lp).await {
        Ok(list) => {
            tracing::info!("Found {} running pods", list.items.len());
            for pod in list.items.iter().take(5) {
                if let Some(name) = &pod.metadata.name {
                    tracing::info!("  - {}", name);
                }
            }
        }
        Err(e) => {
            tracing::warn!("Field selector not supported: {}", e);
            tracing::info!(
                "Note: Field selectors have limited server-side support. Only metadata.name and metadata.namespace are guaranteed."
            );
        }
    }

    tracing::info!("\n3. Client-side field selector parsing");
    let selector_str = "metadata.name=test-pod,status.phase!=Failed";
    match FieldSelector::parse(selector_str) {
        Ok(selectors) => {
            tracing::info!("Parsed {} field selectors from: {}", selectors.len(), selector_str);
            tracing::info!("  (Field selector details omitted)");
        }
        Err(e) => {
            tracing::error!("Failed to parse field selector: {}", e);
        }
    }

    tracing::info!("\n4. Warning about field selector limitations");
    tracing::warn!("Field selectors have server-side limitations:");
    tracing::warn!("  - Most resources only support metadata.name and metadata.namespace");
    tracing::warn!("  - Other fields may not be supported and will return errors");
    tracing::warn!("  - Always test field selectors against your target cluster");

    Ok(())
}
