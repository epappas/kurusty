use anyhow::Result;
use kube::config::Kubeconfig;

pub async fn list() -> Result<()> {
    let kubeconfig = Kubeconfig::read()?;

    tracing::info!("Available contexts:");

    let current = kubeconfig.current_context.as_deref();

    for ctx in &kubeconfig.contexts {
        let is_current = current.map_or(false, |c| c == ctx.name);
        let marker = if is_current { " *" } else { "  " };

        if let Some(context) = &ctx.context {
            println!(
                "{} {} (cluster: {}, user: {})",
                marker,
                ctx.name,
                context.cluster,
                context.user.as_deref().unwrap_or("unknown")
            );
        } else {
            println!("{} {}", marker, ctx.name);
        }
    }

    println!("\nTotal contexts: {}", kubeconfig.contexts.len());

    Ok(())
}

pub async fn current() -> Result<()> {
    let kubeconfig = Kubeconfig::read()?;

    if let Some(current_context) = &kubeconfig.current_context {
        println!("Current context: {}", current_context);

        if let Some(ctx) = kubeconfig
            .contexts
            .iter()
            .find(|c| c.name == *current_context)
        {
            if let Some(context) = &ctx.context {
                println!("  Cluster: {}", context.cluster);
                println!(
                    "  User: {}",
                    context.user.as_deref().unwrap_or("unknown")
                );
                if let Some(ns) = &context.namespace {
                    println!("  Namespace: {}", ns);
                }
            }
        }
    } else {
        println!("No current context set");
    }

    Ok(())
}

pub async fn use_context(context_name: String) -> Result<()> {
    tracing::info!(
        "To switch contexts, use: kubectl config use-context {}",
        context_name
    );
    tracing::info!(
        "Or set the KUBECONFIG environment variable or use --context flag"
    );

    Ok(())
}
