use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{DeleteParams, PostParams};
use kube::Api;
use kurusty_core::{create_client, Result};
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let namespace = "default";
    let api: Api<ConfigMap> = Api::namespaced(client, namespace);

    let name = "example-config";
    let mut data = BTreeMap::new();
    data.insert("key1".to_string(), "value1".to_string());

    tracing::info!("Creating ConfigMap: {}", name);
    let cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            ..Default::default()
        },
        data: Some(data),
        ..Default::default()
    };

    let created = api.create(&PostParams::default(), &cm).await?;
    tracing::info!("Created: {:?}", created.metadata.name);

    tracing::info!("Reading ConfigMap: {}", name);
    let fetched = api.get(name).await?;
    tracing::info!("Fetched data: {:?}", fetched.data);

    tracing::info!("Updating ConfigMap: {}", name);
    let mut updated = fetched.clone();
    if let Some(ref mut data) = updated.data {
        data.insert("key2".to_string(), "value2".to_string());
    }
    let updated_cm = api.replace(name, &PostParams::default(), &updated).await?;
    tracing::info!("Updated data: {:?}", updated_cm.data);

    tracing::info!("Deleting ConfigMap: {}", name);
    api.delete(name, &DeleteParams::default()).await?;
    tracing::info!("Deleted: {}", name);

    Ok(())
}
