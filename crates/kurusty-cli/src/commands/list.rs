use crate::output::{format_dynamic_list, format_list, OutputFormat};
use crate::resource::{ResourceApi, ResourceType};
use anyhow::Result;
use kube::api::ListParams;
use kube::Client;

pub async fn execute(
    client: Client,
    resource_type: ResourceType,
    namespace: Option<&str>,
    output_format: OutputFormat,
    show_labels: bool,
    label_selector: Option<String>,
    field_selector: Option<String>,
) -> Result<()> {
    let api = ResourceApi::new(client, &resource_type, namespace);

    let mut list_params = ListParams::default();

    if let Some(labels) = label_selector {
        list_params = list_params.labels(&labels);
    }

    if let Some(fields) = field_selector {
        list_params = list_params.fields(&fields);
    }

    match api {
        ResourceApi::ConfigMap(api) => {
            let list = api.list(&list_params).await?;
            let output = format_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Pod(api) => {
            let list = api.list(&list_params).await?;
            let output = format_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Service(api) => {
            let list = api.list(&list_params).await?;
            let output = format_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Deployment(api) => {
            let list = api.list(&list_params).await?;
            let output = format_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Secret(api) => {
            let list = api.list(&list_params).await?;
            let output = format_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Namespace(api) => {
            let list = api.list(&list_params).await?;
            let output = format_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
        ResourceApi::Dynamic(api, _) => {
            let list = api.list(&list_params).await?;
            let output = format_dynamic_list(&list.items, &output_format, show_labels)?;
            print!("{}", output);
        }
    }

    Ok(())
}
