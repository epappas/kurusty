use k8s_openapi::api::core::v1::Pod;
use kube::api::{Patch, PatchParams};
use kube::Api;
use kurusty_core::{create_client, Result};
use serde_json::json;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = create_client().await?;
    let pods: Api<Pod> = Api::namespaced(client, "default");

    let pod_name = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "example-pod".to_string());

    tracing::info!("Adding ephemeral container to pod: {}", pod_name);

    let ephemeral_container = json!({
        "name": "debugger",
        "image": "busybox:latest",
        "command": ["sh", "-c", "sleep 3600"],
        "stdin": true,
        "tty": true,
        "targetContainerName": null
    });

    let patch = json!({
        "spec": {
            "ephemeralContainers": [ephemeral_container]
        }
    });

    let pp = PatchParams::default();

    match pods.patch_subresource(
        "ephemeralcontainers",
        &pod_name,
        &pp,
        &Patch::Strategic(patch)
    ).await {
        Ok(patched) => {
            let name = patched.metadata.name.as_deref().unwrap_or("unknown");
            tracing::info!("Successfully patched pod: {}", name);
            if let Some(spec) = patched.spec {
                if let Some(containers) = spec.ephemeral_containers {
                    tracing::info!("Ephemeral containers: {}", containers.len());
                    for ec in containers {
                        tracing::info!("  - {}: {}", ec.name, ec.image.unwrap_or_default());
                    }
                }
            }
        }
        Err(e) => {
            tracing::error!("Failed to patch pod: {}", e);
            tracing::info!("Note: Ensure the pod exists. Usage: cargo run --bin patch_add_ephemeral_container <pod-name>");
        }
    }

    Ok(())
}
