mod commands;
mod output;
mod resource;

use clap::{Parser, Subcommand};
use kurusty_core::create_client_with_options;
use output::OutputFormat;
use resource::ResourceType;
use std::path::PathBuf;
use std::str::FromStr;

#[derive(Parser)]
#[command(name = "kurusty")]
#[command(about = "Kubernetes CLI and SDK utility", version, long_about = None)]
struct Cli {
    #[arg(long)]
    kubeconfig: Option<PathBuf>,

    #[arg(long)]
    context: Option<String>,

    #[arg(short = 'n', long)]
    namespace: Option<String>,

    #[arg(short = 'A', long)]
    all_namespaces: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Get {
        resource: String,
        name: Option<String>,
        #[arg(short = 'o', long, default_value = "yaml")]
        output: String,
        #[arg(long)]
        show_labels: bool,
        #[arg(short = 'l', long)]
        labels: Option<String>,
    },
    List {
        resource: String,
        #[arg(short = 'l', long)]
        labels: Option<String>,
        #[arg(long)]
        field_selector: Option<String>,
        #[arg(short = 'o', long, default_value = "table")]
        output: String,
        #[arg(long)]
        show_labels: bool,
    },
    Create {
        resource: String,
        #[arg(short = 'f', long)]
        from_file: Option<PathBuf>,
        #[arg(long)]
        data: Option<String>,
    },
    Update {
        resource: String,
        name: String,
        #[arg(short = 'f', long)]
        from_file: Option<PathBuf>,
        #[arg(long)]
        data: Option<String>,
    },
    Delete {
        resource: String,
        name: String,
    },
    Patch {
        resource: String,
        name: String,
        #[arg(long)]
        patch: String,
        #[command(subcommand)]
        subcommand: Option<PatchSubcommands>,
    },
    Watch {
        resource: String,
        #[arg(short = 'l', long)]
        labels: Option<String>,
    },
    #[command(subcommand)]
    Context(ContextCommands),
    #[command(subcommand)]
    Convert(ConvertCommands),
    Informer {
        resource: String,
        #[arg(long, default_value = "30")]
        resync_seconds: u64,
    },
}

#[derive(Subcommand)]
enum PatchSubcommands {
    AddEphemeralContainer {
        #[arg(long)]
        container_name: String,
        #[arg(long)]
        image: String,
    },
}

#[derive(Subcommand)]
enum ContextCommands {
    List,
    Current,
    Use { context: String },
}

#[derive(Subcommand)]
enum ConvertCommands {
    JsonToYaml {
        #[arg(short = 'f', long)]
        file: Option<PathBuf>,
    },
    YamlToJson {
        #[arg(short = 'f', long)]
        file: Option<PathBuf>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Context(ctx_cmd) => match ctx_cmd {
            ContextCommands::List => commands::context::list().await?,
            ContextCommands::Current => commands::context::current().await?,
            ContextCommands::Use { context } => {
                commands::context::use_context(context).await?
            }
        },
        Commands::Convert(conv_cmd) => match conv_cmd {
            ConvertCommands::JsonToYaml { file } => {
                commands::convert::json_to_yaml(file).await?
            }
            ConvertCommands::YamlToJson { file } => {
                commands::convert::yaml_to_json(file).await?
            }
        },
        _ => {
            let client = create_client_with_options(
                cli.kubeconfig.as_deref(),
                cli.context.as_deref(),
            )
            .await?;

            let namespace = cli.namespace.as_deref();

            match cli.command {
                Commands::Get {
                    resource,
                    name,
                    output,
                    show_labels,
                    labels,
                } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    let output_format = OutputFormat::from_str(&output)?;

                    if matches!(resource_type, ResourceType::All) || (name.is_none() && resource == "all") {
                        commands::get_all::execute(
                            client,
                            namespace,
                            cli.all_namespaces,
                            output_format,
                            show_labels,
                            labels,
                            None,
                        )
                        .await?;
                    } else if let Some(resource_name) = name {
                        commands::get::execute(
                            client,
                            resource_type,
                            resource_name,
                            namespace,
                            output_format,
                            show_labels,
                        )
                        .await?;
                    } else {
                        return Err(anyhow::anyhow!(
                            "Resource name is required for get command (or use 'get all')"
                        ));
                    }
                }
                Commands::List {
                    resource,
                    labels,
                    field_selector,
                    output,
                    show_labels,
                } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    let output_format = OutputFormat::from_str(&output)?;

                    if matches!(resource_type, ResourceType::All) {
                        commands::get_all::execute(
                            client,
                            namespace,
                            cli.all_namespaces,
                            output_format,
                            show_labels,
                            labels,
                            field_selector,
                        )
                        .await?;
                    } else {
                        commands::list::execute(
                            client,
                            resource_type,
                            namespace,
                            output_format,
                            show_labels,
                            labels,
                            field_selector,
                        )
                        .await?;
                    }
                }
                Commands::Create {
                    resource,
                    from_file,
                    data,
                } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    commands::create::execute(
                        client,
                        resource_type,
                        namespace,
                        from_file,
                        data,
                    )
                    .await?;
                }
                Commands::Update {
                    resource,
                    name,
                    from_file,
                    data,
                } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    commands::update::execute(
                        client,
                        resource_type,
                        name,
                        namespace,
                        from_file,
                        data,
                    )
                    .await?;
                }
                Commands::Delete { resource, name } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    commands::delete::execute(client, resource_type, name, namespace)
                        .await?;
                }
                Commands::Patch {
                    resource,
                    name,
                    patch,
                    subcommand,
                } => {
                    if let Some(PatchSubcommands::AddEphemeralContainer {
                        container_name,
                        image,
                    }) = subcommand
                    {
                        commands::patch::add_ephemeral_container(
                            client,
                            name,
                            namespace,
                            container_name,
                            image,
                        )
                        .await?;
                    } else {
                        let resource_type = ResourceType::from_str(&resource)?;
                        commands::patch::execute(
                            client,
                            resource_type,
                            name,
                            namespace,
                            patch,
                        )
                        .await?;
                    }
                }
                Commands::Watch { resource, labels } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    commands::watch::execute(client, resource_type, namespace, labels)
                        .await?;
                }
                Commands::Informer {
                    resource,
                    resync_seconds,
                } => {
                    let resource_type = ResourceType::from_str(&resource)?;
                    commands::informer::execute(
                        client,
                        resource_type,
                        namespace,
                        resync_seconds,
                    )
                    .await?;
                }
                Commands::Context(_) | Commands::Convert(_) => {
                    unreachable!()
                }
            }
        }
    }

    Ok(())
}
