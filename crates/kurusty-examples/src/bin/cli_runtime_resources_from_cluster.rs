use clap::Parser;
use k8s_openapi::api::core::v1::{ConfigMap, Pod, Service};
use kube::api::ListParams;
use kube::{Api, ResourceExt};
use kurusty_core::create_client;

#[derive(Parser)]
struct Args {
    #[arg(help = "Resource type (e.g., configmap, pod, service)")]
    resource_type: String,

    #[arg(help = "Optional resource name")]
    name: Option<String>,

    #[arg(short = 'n', long, default_value = "default")]
    namespace: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let client = create_client().await?;

    let resource_type = args.resource_type.to_lowercase();
    let resource_type = match resource_type.as_str() {
        "cm" => "configmap",
        "po" => "pod",
        "svc" => "service",
        other => other,
    };

    tracing::info!("Fetching {} from cluster", resource_type);

    match resource_type {
        "configmap" | "configmaps" => {
            let api: Api<ConfigMap> = Api::namespaced(client, &args.namespace);

            if let Some(ref name) = args.name {
                let cm = api.get(name).await?;
                tracing::info!(
                    "ConfigMap: {} (keys: {})",
                    cm.name_any(),
                    cm.data.as_ref().map(|d| d.len()).unwrap_or(0)
                );
            } else {
                let list = api.list(&ListParams::default()).await?;
                tracing::info!("Found {} ConfigMaps:", list.items.len());
                for cm in list.items {
                    tracing::info!("  - {}", cm.name_any());
                }
            }
        }
        "pod" | "pods" => {
            let api: Api<Pod> = Api::namespaced(client, &args.namespace);

            if let Some(ref name) = args.name {
                let pod = api.get(name).await?;
                let phase = pod
                    .status
                    .as_ref()
                    .and_then(|s| s.phase.as_deref())
                    .unwrap_or("Unknown");
                tracing::info!("Pod: {} (phase: {})", pod.name_any(), phase);
            } else {
                let list = api.list(&ListParams::default()).await?;
                tracing::info!("Found {} Pods:", list.items.len());
                for pod in list.items {
                    let phase = pod
                        .status
                        .as_ref()
                        .and_then(|s| s.phase.as_deref())
                        .unwrap_or("Unknown");
                    tracing::info!("  - {} ({})", pod.name_any(), phase);
                }
            }
        }
        "service" | "services" => {
            let api: Api<Service> = Api::namespaced(client, &args.namespace);

            if let Some(ref name) = args.name {
                let svc = api.get(name).await?;
                tracing::info!("Service: {}", svc.name_any());
            } else {
                let list = api.list(&ListParams::default()).await?;
                tracing::info!("Found {} Services:", list.items.len());
                for svc in list.items {
                    tracing::info!("  - {}", svc.name_any());
                }
            }
        }
        _ => {
            tracing::error!("Unsupported resource type: {}", resource_type);
            tracing::info!("Supported types: configmap (cm), pod (po), service (svc)");
        }
    }

    Ok(())
}
