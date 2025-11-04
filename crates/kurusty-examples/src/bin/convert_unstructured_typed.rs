use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::DynamicObject;
use kurusty_core::Result;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    tracing::info!("Converting between typed and unstructured representations");

    tracing::info!("\n1. Typed → Unstructured");

    let mut data = BTreeMap::new();
    data.insert("database".to_string(), "postgres".to_string());
    data.insert("host".to_string(), "localhost".to_string());

    let typed_cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some("app-config".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        data: Some(data),
        ..Default::default()
    };

    tracing::info!("Typed ConfigMap: {}", typed_cm.metadata.name.as_ref().unwrap());

    let value = serde_json::to_value(&typed_cm)?;
    let dynamic: DynamicObject = serde_json::from_value(value)?;

    tracing::info!("Converted to DynamicObject");
    if let Some(name) = &dynamic.metadata.name {
        tracing::info!("  Name: {}", name);
    }
    if let Some(data) = dynamic.data.get("data") {
        tracing::info!("  Data: {:?}", data);
    }

    tracing::info!("\n2. Unstructured → Typed");

    let json_value = serde_json::json!({
        "apiVersion": "v1",
        "kind": "ConfigMap",
        "metadata": {
            "name": "dynamic-config",
            "namespace": "default"
        },
        "data": {
            "key1": "value1",
            "key2": "value2"
        }
    });

    let dynamic_obj: DynamicObject = serde_json::from_value(json_value)?;
    tracing::info!("DynamicObject: {}", dynamic_obj.metadata.name.as_ref().unwrap());

    let typed_value = serde_json::to_value(&dynamic_obj)?;
    let typed: ConfigMap = serde_json::from_value(typed_value)?;

    tracing::info!("Converted to typed ConfigMap");
    if let Some(name) = &typed.metadata.name {
        tracing::info!("  Name: {}", name);
    }
    if let Some(data) = &typed.data {
        tracing::info!("  Data keys: {}", data.len());
        for (key, value) in data {
            tracing::info!("    {}: {}", key, value);
        }
    }

    tracing::info!("\n3. Round-trip conversion");
    let original = ConfigMap {
        metadata: ObjectMeta {
            name: Some("round-trip".to_string()),
            ..Default::default()
        },
        data: Some(BTreeMap::from([
            ("test".to_string(), "value".to_string())
        ])),
        ..Default::default()
    };

    let as_dynamic: DynamicObject = serde_json::from_value(serde_json::to_value(&original)?)?;
    let back_to_typed: ConfigMap = serde_json::from_value(serde_json::to_value(&as_dynamic)?)?;

    tracing::info!("Round-trip successful:");
    tracing::info!("  Original name: {}", original.metadata.name.as_ref().unwrap());
    tracing::info!("  After round-trip: {}", back_to_typed.metadata.name.as_ref().unwrap());

    Ok(())
}
