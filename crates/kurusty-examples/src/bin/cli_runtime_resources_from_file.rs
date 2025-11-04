use clap::Parser;
use kube::api::DynamicObject;
use std::path::PathBuf;

#[derive(Parser)]
struct Args {
    #[arg(short = 'f', long, help = "Path to YAML or JSON file")]
    file: PathBuf,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    tracing::info!("Loading resources from file: {}", args.file.display());

    let content = std::fs::read_to_string(&args.file)?;

    let is_yaml = args
        .file
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e == "yaml" || e == "yml")
        .unwrap_or(false);

    if is_yaml {
        tracing::info!("Detected YAML format");

        for doc_str in content.split("---") {
            let doc_str = doc_str.trim();
            if doc_str.is_empty() {
                continue;
            }

            match serde_yaml::from_str::<serde_yaml::Value>(doc_str) {
                Ok(value) => {
                    if let Ok(obj) = serde_json::from_value::<DynamicObject>(
                        serde_json::to_value(&value)?
                    ) {
                        if let Some(name) = obj.metadata.name {
                            let kind = obj.data.get("kind")
                                .and_then(|k| k.as_str())
                                .unwrap_or("Unknown");
                            tracing::info!("  Resource: {} / {}", kind, name);
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!("Failed to parse document: {}", e);
                }
            }
        }
    } else {
        tracing::info!("Detected JSON format");

        let obj: DynamicObject = serde_json::from_str(&content)?;

        if let Some(name) = obj.metadata.name {
            let kind = obj.data.get("kind")
                .and_then(|k| k.as_str())
                .unwrap_or("Unknown");
            tracing::info!("Loaded resource: {} / {}", kind, name);
        }
    }

    Ok(())
}
