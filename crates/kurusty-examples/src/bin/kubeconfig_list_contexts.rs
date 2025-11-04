use kube::config::Kubeconfig;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    tracing::info!("Reading kubeconfig and listing all contexts");

    let kubeconfig = Kubeconfig::read()?;

    tracing::info!("Available contexts:");

    let current = kubeconfig.current_context.as_deref();

    for ctx in &kubeconfig.contexts {
        let is_current = current.is_some_and(|c| c == ctx.name);
        let marker = if is_current { " *" } else { "  " };

        if let Some(context) = &ctx.context {
            tracing::info!(
                "{} {} (cluster: {}, user: {})",
                marker,
                ctx.name,
                context.cluster,
                context.user.as_deref().unwrap_or("unknown")
            );
        } else {
            tracing::info!("{} {}", marker, ctx.name);
        }
    }

    tracing::info!("\nTotal contexts: {}", kubeconfig.contexts.len());

    Ok(())
}
