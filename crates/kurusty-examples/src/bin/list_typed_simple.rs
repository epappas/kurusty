use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{DeleteParams, ListParams, PostParams};
use kube::Api;
use kurusty_core::{create_client, Result};
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let api: Api<ConfigMap> = Api::namespaced(client, "default");

    tracing::info!("Creating 10 ConfigMaps with matching labels");
    for i in 0..10 {
        let name = format!("test-config-{}", i);
        let mut labels = BTreeMap::new();
        labels.insert("app".to_string(), "test-app".to_string());
        labels.insert("instance".to_string(), format!("instance-{}", i));

        let mut data = BTreeMap::new();
        data.insert("index".to_string(), i.to_string());

        let cm = ConfigMap {
            metadata: ObjectMeta {
                name: Some(name.clone()),
                labels: Some(labels),
                ..Default::default()
            },
            data: Some(data),
            ..Default::default()
        };

        api.create(&PostParams::default(), &cm).await?;
        tracing::info!("Created: {}", name);
    }

    tracing::info!("Listing ConfigMaps with label app=test-app");
    let lp = ListParams::default().labels("app=test-app");
    let list = api.list(&lp).await?;
    tracing::info!("Found {} ConfigMaps", list.items.len());

    for cm in &list.items {
        if let Some(name) = &cm.metadata.name {
            if let Some(labels) = &cm.metadata.labels {
                tracing::info!("  - {}: labels={:?}", name, labels);
            }
        }
    }

    tracing::info!("Listing ConfigMaps with multiple label selectors");
    let lp = ListParams::default().labels("app=test-app,instance=instance-5");
    let filtered_list = api.list(&lp).await?;
    tracing::info!("Found {} ConfigMaps with both labels", filtered_list.items.len());

    tracing::info!("Cleaning up: deleting all test ConfigMaps");
    for cm in list.items {
        if let Some(name) = cm.metadata.name {
            api.delete(&name, &DeleteParams::default()).await?;
            tracing::info!("Deleted: {}", name);
        }
    }

    Ok(())
}
