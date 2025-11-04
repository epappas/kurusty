use kube::api::DynamicObject;
use kurusty_core::serialization::{from_yaml, to_yaml};
use kurusty_core::Result;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    tracing::info!("Creating unstructured Service");

    let data = json!({
        "apiVersion": "v1",
        "kind": "Service",
        "metadata": {
            "name": "my-service",
            "namespace": "default"
        },
        "spec": {
            "selector": {
                "app": "MyApp"
            },
            "ports": [
                {
                    "protocol": "TCP",
                    "port": 80,
                    "targetPort": 9376
                }
            ]
        }
    });

    let obj: DynamicObject = serde_json::from_value(data)?;

    tracing::info!("Serializing unstructured Service to YAML");
    let yaml = to_yaml(&obj)?;
    println!("{}", yaml);

    tracing::info!("Deserializing YAML to unstructured object");
    let deserialized: DynamicObject = from_yaml(&yaml)?;

    if let Some(name) = deserialized.metadata.name {
        tracing::info!("Deserialized Service name: {}", name);
    }

    if let Some(spec) = deserialized.data.get("spec") {
        tracing::info!("Service spec: {:?}", spec);
    }

    Ok(())
}
