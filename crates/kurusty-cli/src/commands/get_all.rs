use crate::output::{format_list, OutputFormat};
use crate::resource::ResourceType;
use anyhow::Result;
use k8s_openapi::api::apps::v1::Deployment;
use k8s_openapi::api::core::v1::{ConfigMap, Pod, Secret, Service};
use kube::api::ListParams;
use kube::{Api, Client};

pub async fn execute(
    client: Client,
    namespace: Option<&str>,
    all_namespaces: bool,
    output_format: OutputFormat,
    show_labels: bool,
    label_selector: Option<String>,
    field_selector: Option<String>,
) -> Result<()> {
    let mut list_params = ListParams::default();

    if let Some(labels) = label_selector {
        list_params = list_params.labels(&labels);
    }

    if let Some(fields) = field_selector {
        list_params = list_params.fields(&fields);
    }

    let resource_types = ResourceType::common_types();

    for resource_type in resource_types {
        match resource_type {
            ResourceType::Pod => {
                list_resource_type::<Pod>(
                    &client,
                    "Pod",
                    namespace,
                    all_namespaces,
                    &list_params,
                    &output_format,
                    show_labels,
                )
                .await?;
            }
            ResourceType::Service => {
                list_resource_type::<Service>(
                    &client,
                    "Service",
                    namespace,
                    all_namespaces,
                    &list_params,
                    &output_format,
                    show_labels,
                )
                .await?;
            }
            ResourceType::Deployment => {
                list_resource_type::<Deployment>(
                    &client,
                    "Deployment",
                    namespace,
                    all_namespaces,
                    &list_params,
                    &output_format,
                    show_labels,
                )
                .await?;
            }
            ResourceType::ConfigMap => {
                list_resource_type::<ConfigMap>(
                    &client,
                    "ConfigMap",
                    namespace,
                    all_namespaces,
                    &list_params,
                    &output_format,
                    show_labels,
                )
                .await?;
            }
            ResourceType::Secret => {
                list_resource_type::<Secret>(
                    &client,
                    "Secret",
                    namespace,
                    all_namespaces,
                    &list_params,
                    &output_format,
                    show_labels,
                )
                .await?;
            }
            _ => {}
        }
    }

    Ok(())
}

async fn list_resource_type<K>(
    client: &Client,
    type_name: &str,
    namespace: Option<&str>,
    all_namespaces: bool,
    list_params: &ListParams,
    output_format: &OutputFormat,
    show_labels: bool,
) -> Result<()>
where
    K: kube::Resource<Scope = kube::core::NamespaceResourceScope>,
    K: serde::Serialize,
    K: serde::de::DeserializeOwned,
    K: Clone,
    K: std::fmt::Debug,
    <K as kube::Resource>::DynamicType: Default,
{
    let api: Api<K> = if all_namespaces || namespace.is_none() {
        Api::all(client.clone())
    } else {
        Api::namespaced(client.clone(), namespace.unwrap())
    };

    let list = api.list(list_params).await?;

    if !list.items.is_empty() {
        println!("\n{}", type_name.to_uppercase());
        let output = format_list(&list.items, output_format, show_labels)?;
        print!("{}", output);
    }

    Ok(())
}
