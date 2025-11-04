use crate::resource::{ResourceApi, ResourceType};
use anyhow::Result;
use k8s_openapi::api::core::v1::Pod;
use kube::api::{Patch, PatchParams};
use kube::Client;
use serde_json::json;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    name: String,
    namespace: Option<&str>,
    patch_data: String,
) -> Result<()> {
    let api = ResourceApi::new(client, &resource_type, namespace);

    let patch_value: serde_json::Value = serde_json::from_str(&patch_data)?;

    match api {
        ResourceApi::ConfigMap(api) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("ConfigMap patched: {}", name);
        }
        ResourceApi::Pod(api) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("Pod patched: {}", name);
        }
        ResourceApi::Service(api) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("Service patched: {}", name);
        }
        ResourceApi::Deployment(api) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("Deployment patched: {}", name);
        }
        ResourceApi::Secret(api) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("Secret patched: {}", name);
        }
        ResourceApi::Namespace(api) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("Namespace patched: {}", name);
        }
        ResourceApi::Dynamic(api, _) => {
            let patch = Patch::Strategic(&patch_value);
            api.patch(&name, &PatchParams::default(), &patch).await?;
            tracing::info!("{} patched: {}", resource_type.kind(), name);
        }
    }

    Ok(())
}

pub async fn add_ephemeral_container(
    client: Client,
    pod_name: String,
    namespace: Option<&str>,
    container_name: String,
    image: String,
) -> Result<()> {
    let ns = namespace.unwrap_or("default");
    let api: kube::Api<Pod> = kube::Api::namespaced(client, ns);

    let patch = json!({
        "spec": {
            "ephemeralContainers": [{
                "name": container_name,
                "image": image,
                "stdin": true,
                "tty": true,
                "command": ["/bin/sh"]
            }]
        }
    });

    api.patch_subresource(
        "ephemeralcontainers",
        &pod_name,
        &PatchParams::default(),
        &Patch::Strategic(&patch),
    )
    .await?;

    tracing::info!(
        "Ephemeral container '{}' added to Pod '{}'",
        container_name,
        pod_name
    );

    Ok(())
}
