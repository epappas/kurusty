use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{DeleteParams, PostParams};
use kube::Api;
use kurusty_core::{create_client, retry_on_conflict, Result};
use std::collections::BTreeMap;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let api: Api<ConfigMap> = Api::namespaced(client.clone(), "default");

    let name = "retry-test-config";

    tracing::info!("Creating initial ConfigMap");
    let cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            ..Default::default()
        },
        data: Some(BTreeMap::from([
            ("counter".to_string(), "0".to_string())
        ])),
        ..Default::default()
    };

    api.create(&PostParams::default(), &cm).await?;

    tracing::info!("Simulating concurrent updates with retry_on_conflict");

    let api_clone = api.clone();
    let name_clone = name.to_string();

    let handle1 = tokio::spawn(async move {
        retry_on_conflict(5, || async {
            let mut cm = api_clone.get(&name_clone).await?;

            if let Some(ref mut data) = cm.data {
                let counter: i32 = data
                    .get("counter")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
                data.insert("counter".to_string(), (counter + 1).to_string());
                data.insert("updated_by".to_string(), "worker1".to_string());
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            api_clone
                .replace(&name_clone, &PostParams::default(), &cm)
                .await?;

            Ok(())
        })
        .await
    });

    let api_clone = api.clone();
    let name_clone = name.to_string();

    let handle2 = tokio::spawn(async move {
        retry_on_conflict(5, || async {
            let mut cm = api_clone.get(&name_clone).await?;

            if let Some(ref mut data) = cm.data {
                let counter: i32 = data
                    .get("counter")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0);
                data.insert("counter".to_string(), (counter + 1).to_string());
                data.insert("updated_by".to_string(), "worker2".to_string());
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

            api_clone
                .replace(&name_clone, &PostParams::default(), &cm)
                .await?;

            Ok(())
        })
        .await
    });

    match handle1.await {
        Ok(Ok(())) => tracing::info!("Worker 1 succeeded"),
        Ok(Err(e)) => tracing::error!("Worker 1 failed: {}", e),
        Err(e) => tracing::error!("Worker 1 panicked: {}", e),
    }

    match handle2.await {
        Ok(Ok(())) => tracing::info!("Worker 2 succeeded"),
        Ok(Err(e)) => tracing::error!("Worker 2 failed: {}", e),
        Err(e) => tracing::error!("Worker 2 panicked: {}", e),
    }

    let final_cm = api.get(name).await?;
    if let Some(data) = final_cm.data {
        tracing::info!("Final state:");
        for (key, value) in data {
            tracing::info!("  {}: {}", key, value);
        }
    }

    tracing::info!("Cleaning up");
    api.delete(name, &DeleteParams::default()).await?;

    Ok(())
}
