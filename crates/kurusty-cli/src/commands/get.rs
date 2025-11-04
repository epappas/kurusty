use crate::output::{format_dynamic_output, format_output, OutputFormat};
use crate::resource::{ResourceApi, ResourceType};
use anyhow::Result;
use kube::Client;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    name: String,
    namespace: Option<&str>,
    output_format: OutputFormat,
    show_labels: bool,
) -> Result<()> {
    let api = ResourceApi::new(client, &resource_type, namespace);

    match api {
        ResourceApi::ConfigMap(api) => {
            let resource = api.get(&name).await?;
            let output = format_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Pod(api) => {
            let resource = api.get(&name).await?;
            let output = format_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Service(api) => {
            let resource = api.get(&name).await?;
            let output = format_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Deployment(api) => {
            let resource = api.get(&name).await?;
            let output = format_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Secret(api) => {
            let resource = api.get(&name).await?;
            let output = format_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Namespace(api) => {
            let resource = api.get(&name).await?;
            let output = format_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Dynamic(api, _) => {
            let resource = api.get(&name).await?;
            let output = format_dynamic_output(&resource, &output_format, show_labels)?;
            print!("{}", output);
        }
    }

    Ok(())
}
