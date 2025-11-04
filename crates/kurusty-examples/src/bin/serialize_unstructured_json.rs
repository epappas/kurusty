use kube::api::DynamicObject;
use kurusty_core::serialization::{from_json, to_json};
use kurusty_core::Result;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    tracing::info!("Creating unstructured ConfigMap");

    let data = json!({
        "apiVersion": "v1",
        "kind": "ConfigMap",
        "metadata": {
            "name": "unstructured-config",
            "namespace": "default"
        },
        "data": {
            "key1": "value1",
            "key2": "value2"
        }
    });

    let obj: DynamicObject = serde_json::from_value(data)?;

    tracing::info!("Serializing unstructured object to JSON");
    let json = to_json(&obj)?;
    println!("{}", json);

    tracing::info!("Deserializing JSON to unstructured object");
    let deserialized: DynamicObject = from_json(&json)?;

    if let Some(name) = deserialized.metadata.name {
        tracing::info!("Deserialized object name: {}", name);
    }

    if let Some(data) = deserialized.data.get("data") {
        tracing::info!("Data field: {:?}", data);
    }

    tracing::info!("Accessing nested fields via data map");
    if let Some(kind) = deserialized.data.get("kind") {
        tracing::info!("Kind: {}", kind);
    }

    Ok(())
}
