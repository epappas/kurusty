use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kurusty_core::serialization::{from_json, to_json};
use kurusty_core::Result;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let mut data = BTreeMap::new();
    data.insert("key1".to_string(), "value1".to_string());
    data.insert("key2".to_string(), "value2".to_string());

    let cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some("my-config".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        data: Some(data),
        ..Default::default()
    };

    tracing::info!("Serializing ConfigMap to JSON");
    let json = to_json(&cm)?;
    println!("{}", json);

    tracing::info!("Deserializing JSON to ConfigMap");
    let deserialized: ConfigMap = from_json(&json)?;
    tracing::info!(
        "Deserialized ConfigMap: {}",
        deserialized.metadata.name.unwrap_or_else(|| "unknown".to_string())
    );

    Ok(())
}
