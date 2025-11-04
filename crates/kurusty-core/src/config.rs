use crate::error::Result;
use kube::{Client, Config};
use kube::config::{KubeConfigOptions, Kubeconfig};
use std::path::Path;

pub async fn create_client() -> Result<Client> {
    let config = Config::infer().await?;
    Ok(Client::try_from(config)?)
}

pub async fn create_client_with_context(context: &str) -> Result<Client> {
    let options = KubeConfigOptions {
        context: Some(context.to_string()),
        ..Default::default()
    };
    let config = Config::from_kubeconfig(&options).await?;
    Ok(Client::try_from(config)?)
}

pub async fn create_client_with_kubeconfig(path: &Path) -> Result<Client> {
    let kubeconfig = Kubeconfig::read_from(path)?;
    let config = Config::from_custom_kubeconfig(kubeconfig, &Default::default()).await?;
    Ok(Client::try_from(config)?)
}

pub async fn create_client_with_options(
    kubeconfig_path: Option<&Path>,
    context: Option<&str>,
) -> Result<Client> {
    if let Some(path) = kubeconfig_path {
        let kubeconfig = Kubeconfig::read_from(path)?;
        let options = KubeConfigOptions {
            context: context.map(String::from),
            ..Default::default()
        };
        let config = Config::from_custom_kubeconfig(kubeconfig, &options).await?;
        Ok(Client::try_from(config)?)
    } else if let Some(ctx) = context {
        create_client_with_context(ctx).await
    } else {
        create_client().await
    }
}

pub async fn list_contexts() -> Result<Vec<String>> {
    let kubeconfig = Kubeconfig::read()?;
    Ok(kubeconfig
        .contexts
        .iter()
        .map(|ctx| ctx.name.clone())
        .collect())
}

pub async fn retry_on_conflict<F, Fut, T>(
    max_retries: usize,
    mut operation: F,
) -> Result<T>
where
    F: FnMut() -> Fut,
    Fut: std::future::Future<Output = Result<T>>,
{
    let mut retries = 0;
    loop {
        match operation().await {
            Ok(result) => return Ok(result),
            Err(e) if e.is_conflict() && retries < max_retries => {
                let delay = 2_u64.pow(retries as u32) * 500;
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
                retries += 1;
            }
            Err(e) => return Err(e),
        }
    }
}
