use clap::Parser;
use k8s_openapi::api::core::v1::ConfigMap;
use kube::api::ListParams;
use kube::Api;
use kurusty_core::create_client;
use serde::Serialize;

#[derive(Parser)]
struct Args {
    #[arg(short = 'o', long, default_value = "yaml")]
    output: String,
}

enum OutputFormat {
    Yaml,
    Json,
    Table,
    Name,
}

impl OutputFormat {
    fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => OutputFormat::Json,
            "table" => OutputFormat::Table,
            "name" => OutputFormat::Name,
            _ => OutputFormat::Yaml,
        }
    }

    fn print<T: Serialize>(&self, obj: &T) -> anyhow::Result<()> {
        match self {
            OutputFormat::Yaml => {
                let yaml = serde_yaml::to_string(obj)?;
                println!("{}", yaml);
            }
            OutputFormat::Json => {
                let json = serde_json::to_string_pretty(obj)?;
                println!("{}", json);
            }
            OutputFormat::Table => {
                self.print_table(obj)?;
            }
            OutputFormat::Name => {
                self.print_name(obj)?;
            }
        }
        Ok(())
    }

    fn print_table<T: Serialize>(&self, obj: &T) -> anyhow::Result<()> {
        let value: serde_json::Value = serde_json::to_value(obj)?;

        println!("{:<30} {:<20}", "NAME", "NAMESPACE");
        println!("{}", "-".repeat(52));

        if let Some(items) = value.get("items").and_then(|v| v.as_array()) {
            for item in items {
                if let Some(metadata) = item.get("metadata") {
                    let name = metadata
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("N/A");
                    let namespace = metadata
                        .get("namespace")
                        .and_then(|v| v.as_str())
                        .unwrap_or("default");
                    println!("{:<30} {:<20}", name, namespace);
                }
            }
        } else if let Some(metadata) = value.get("metadata") {
            let name = metadata
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("N/A");
            let namespace = metadata
                .get("namespace")
                .and_then(|v| v.as_str())
                .unwrap_or("default");
            println!("{:<30} {:<20}", name, namespace);
        }

        Ok(())
    }

    fn print_name<T: Serialize>(&self, obj: &T) -> anyhow::Result<()> {
        let value: serde_json::Value = serde_json::to_value(obj)?;

        if let Some(items) = value.get("items").and_then(|v| v.as_array()) {
            for item in items {
                if let Some(metadata) = item.get("metadata") {
                    if let Some(name) = metadata.get("name").and_then(|v| v.as_str()) {
                        println!("{}", name);
                    }
                }
            }
        } else if let Some(metadata) = value.get("metadata") {
            if let Some(name) = metadata.get("name").and_then(|v| v.as_str()) {
                println!("{}", name);
            }
        }

        Ok(())
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();
    let format = OutputFormat::from_str(&args.output);

    let client = create_client().await?;
    let api: Api<ConfigMap> = Api::namespaced(client, "default");

    tracing::info!("Listing ConfigMaps with output format: {}", args.output);

    let list = api.list(&ListParams::default()).await?;

    format.print(&list)?;

    Ok(())
}
