use clap::Parser;
use kube::config::KubeConfigOptions;
use kube::{Client, Config};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "cli-runtime-flags")]
#[command(about = "Example demonstrating CLI flags for Kubernetes configuration")]
struct Args {
    #[arg(long)]
    kubeconfig: Option<PathBuf>,

    #[arg(long)]
    context: Option<String>,

    #[arg(long)]
    cluster: Option<String>,

    #[arg(long)]
    user: Option<String>,

    #[arg(short = 'n', long)]
    namespace: Option<String>,
}

impl Args {
    pub async fn to_config(&self) -> anyhow::Result<Config> {
        let options = KubeConfigOptions {
            context: self.context.clone(),
            cluster: self.cluster.clone(),
            user: self.user.clone(),
        };

        let config = if let Some(path) = &self.kubeconfig {
            let kubeconfig = kube::config::Kubeconfig::read_from(path)?;
            Config::from_custom_kubeconfig(kubeconfig, &options).await?
        } else {
            Config::from_kubeconfig(&options).await?
        };

        Ok(config)
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    tracing::info!("CLI Runtime Flags Example");
    tracing::info!("Parsed arguments: {:?}", args);

    let config = args.to_config().await?;
    let client = Client::try_from(config)?;

    tracing::info!("Successfully created client from CLI flags");

    let server_version = client.apiserver_version().await?;
    tracing::info!(
        "Connected to Kubernetes cluster version: {}.{}",
        server_version.major,
        server_version.minor
    );

    if let Some(ns) = args.namespace {
        tracing::info!("Target namespace: {}", ns);
    }

    Ok(())
}
