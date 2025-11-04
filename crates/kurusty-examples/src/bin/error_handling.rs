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
    let api: Api<ConfigMap> = Api::namespaced(client, "default");

    tracing::info!("Testing error handling patterns");

    tracing::info!("\n1. Testing NotFound error");
    match api.get("non-existent-configmap").await {
        Ok(_) => {
            tracing::info!("ConfigMap exists (unexpected)");
        }
        Err(e) => {
            let kurusty_err = kurusty_core::KurustyError::from(e);
            if kurusty_err.is_not_found() {
                tracing::info!("✓ Correctly detected NotFound error");
            } else {
                tracing::error!("✗ Expected NotFound error, got: {:?}", kurusty_err);
            }
        }
    }

    tracing::info!("\n2. Testing AlreadyExists error");
    let name = "test-error-handling";
    let cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            ..Default::default()
        },
        data: Some(BTreeMap::from([
            ("key".to_string(), "value".to_string())
        ])),
        ..Default::default()
    };

    api.create(&PostParams::default(), &cm).await?;
    tracing::info!("Created ConfigMap: {}", name);

    match api.create(&PostParams::default(), &cm).await {
        Ok(_) => {
            tracing::warn!("Second create succeeded (unexpected)");
        }
        Err(e) => {
            let kurusty_err = kurusty_core::KurustyError::from(e);
            if kurusty_err.is_already_exists() {
                tracing::info!("✓ Correctly detected AlreadyExists error");
            } else {
                tracing::info!("Note: Error was: {:?}", kurusty_err);
                tracing::info!("(AlreadyExists may be reported as Conflict depending on Kubernetes version)");
            }
        }
    }

    tracing::info!("\n3. Testing Conflict error (optimistic locking)");
    let fetched = api.get(name).await?;

    let mut update1 = fetched.clone();
    if let Some(ref mut data) = update1.data {
        data.insert("update1".to_string(), "first".to_string());
    }

    let mut update2 = fetched.clone();
    if let Some(ref mut data) = update2.data {
        data.insert("update2".to_string(), "second".to_string());
    }

    api.replace(name, &PostParams::default(), &update1).await?;
    tracing::info!("First update succeeded");

    match api.replace(name, &PostParams::default(), &update2).await {
        Ok(_) => {
            tracing::warn!("Second update succeeded (unexpected)");
        }
        Err(e) => {
            let kurusty_err = kurusty_core::KurustyError::from(e);
            if kurusty_err.is_conflict() {
                tracing::info!("✓ Correctly detected Conflict error");
            } else {
                tracing::error!("✗ Expected Conflict error, got: {:?}", kurusty_err);
            }
        }
    }

    tracing::info!("\nCleaning up");
    api.delete(name, &DeleteParams::default()).await?;
    tracing::info!("Deleted ConfigMap: {}", name);

    Ok(())
}
