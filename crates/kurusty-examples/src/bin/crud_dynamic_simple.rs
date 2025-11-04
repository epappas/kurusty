use kube::api::{Api, DeleteParams, DynamicObject, PostParams};
use kube::discovery::ApiResource;
use kube::ResourceExt;
use kurusty_core::{create_client, Result};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;

    let gvk = kube::core::GroupVersionKind {
        group: "".to_string(),
        version: "v1".to_string(),
        kind: "ConfigMap".to_string(),
    };

    let api_resource = ApiResource {
        group: gvk.group.clone(),
        version: gvk.version.clone(),
        api_version: if gvk.group.is_empty() {
            gvk.version.clone()
        } else {
            format!("{}/{}", gvk.group, gvk.version)
        },
        kind: gvk.kind.clone(),
        plural: "configmaps".to_string(),
    };

    let api: Api<DynamicObject> = Api::namespaced_with(client, "default", &api_resource);

    let name = "dynamic-example";
    tracing::info!("Creating dynamic ConfigMap: {}", name);

    let data = json!({
        "apiVersion": "v1",
        "kind": "ConfigMap",
        "metadata": {
            "name": name
        },
        "data": {
            "key1": "value1"
        }
    });

    let obj: DynamicObject = serde_json::from_value(data)?;
    let created = api.create(&PostParams::default(), &obj).await?;
    tracing::info!("Created: {}", created.name_any());

    tracing::info!("Reading dynamic ConfigMap");
    let fetched = api.get(name).await?;
    if let Some(data) = fetched.data.get("data") {
        tracing::info!("Data: {:?}", data);
    }

    tracing::info!("Updating dynamic ConfigMap");
    let mut updated = fetched.clone();
    if let Some(data_map) = updated.data.get_mut("data") {
        if let Some(obj) = data_map.as_object_mut() {
            obj.insert("key2".to_string(), json!("value2"));
        }
    }
    api.replace(name, &PostParams::default(), &updated).await?;
    tracing::info!("Updated");

    tracing::info!("Deleting dynamic ConfigMap");
    api.delete(name, &DeleteParams::default()).await?;
    tracing::info!("Deleted");

    Ok(())
}
