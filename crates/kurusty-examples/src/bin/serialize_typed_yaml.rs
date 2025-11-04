use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kurusty_core::serialization::{from_yaml, to_yaml};
use kurusty_core::Result;
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let mut data = BTreeMap::new();
    data.insert("database".to_string(), "postgres".to_string());
    data.insert("host".to_string(), "localhost".to_string());
    data.insert("port".to_string(), "5432".to_string());

    let cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some("app-config".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        data: Some(data),
        ..Default::default()
    };

    tracing::info!("Serializing ConfigMap to YAML");
    let yaml = to_yaml(&cm)?;
    println!("{}", yaml);

    tracing::info!("Deserializing YAML to ConfigMap");
    let deserialized: ConfigMap = from_yaml(&yaml)?;
    tracing::info!(
        "Deserialized ConfigMap: {}",
        deserialized.metadata.name.unwrap_or_else(|| "unknown".to_string())
    );

    if let Some(data) = deserialized.data {
        tracing::info!("Data fields:");
        for (key, value) in data {
            tracing::info!("  {}: {}", key, value);
        }
    }

    Ok(())
}
