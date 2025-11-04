use k8s_openapi::api::apps::v1::Deployment;
use k8s_openapi::api::core::v1::{ConfigMap, Namespace, Pod, Secret, Service};
use kube::api::DynamicObject;
use kube::discovery::ApiResource;
use kube::{Api, Client};
use std::str::FromStr;

#[derive(Debug, Clone)]
pub enum ResourceType {
    All,
    ConfigMap,
    Pod,
    Service,
    Deployment,
    Secret,
    Namespace,
    Dynamic(String),
}

impl FromStr for ResourceType {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "all" => Ok(ResourceType::All),
            "configmap" | "cm" | "configmaps" => Ok(ResourceType::ConfigMap),
            "pod" | "po" | "pods" => Ok(ResourceType::Pod),
            "service" | "svc" | "services" => Ok(ResourceType::Service),
            "deployment" | "deploy" | "deployments" => Ok(ResourceType::Deployment),
            "secret" | "secrets" => Ok(ResourceType::Secret),
            "namespace" | "ns" | "namespaces" => Ok(ResourceType::Namespace),
            _ => Ok(ResourceType::Dynamic(s.to_string())),
        }
    }
}

impl ResourceType {
    pub fn plural(&self) -> String {
        match self {
            ResourceType::All => "all".to_string(),
            ResourceType::ConfigMap => "configmaps".to_string(),
            ResourceType::Pod => "pods".to_string(),
            ResourceType::Service => "services".to_string(),
            ResourceType::Deployment => "deployments".to_string(),
            ResourceType::Secret => "secrets".to_string(),
            ResourceType::Namespace => "namespaces".to_string(),
            ResourceType::Dynamic(s) => {
                if s.ends_with('s') {
                    s.clone()
                } else {
                    format!("{}s", s)
                }
            }
        }
    }

    pub fn kind(&self) -> String {
        match self {
            ResourceType::All => "All".to_string(),
            ResourceType::ConfigMap => "ConfigMap".to_string(),
            ResourceType::Pod => "Pod".to_string(),
            ResourceType::Service => "Service".to_string(),
            ResourceType::Deployment => "Deployment".to_string(),
            ResourceType::Secret => "Secret".to_string(),
            ResourceType::Namespace => "Namespace".to_string(),
            ResourceType::Dynamic(s) => {
                let mut chars = s.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            }
        }
    }

    pub fn api_version(&self) -> String {
        match self {
            ResourceType::All => "v1".to_string(),
            ResourceType::ConfigMap
            | ResourceType::Pod
            | ResourceType::Service
            | ResourceType::Secret
            | ResourceType::Namespace => "v1".to_string(),
            ResourceType::Deployment => "apps/v1".to_string(),
            ResourceType::Dynamic(_) => "v1".to_string(),
        }
    }

    pub fn group(&self) -> String {
        match self {
            ResourceType::Deployment => "apps".to_string(),
            ResourceType::All
            | ResourceType::ConfigMap
            | ResourceType::Pod
            | ResourceType::Service
            | ResourceType::Secret
            | ResourceType::Namespace
            | ResourceType::Dynamic(_) => String::new(),
        }
    }

    pub fn is_namespaced(&self) -> bool {
        !matches!(self, ResourceType::Namespace | ResourceType::All)
    }

    pub fn common_types() -> Vec<ResourceType> {
        vec![
            ResourceType::Pod,
            ResourceType::Service,
            ResourceType::Deployment,
            ResourceType::ConfigMap,
            ResourceType::Secret,
        ]
    }
}

pub enum ResourceApi {
    ConfigMap(Api<ConfigMap>),
    Pod(Api<Pod>),
    Service(Api<Service>),
    Deployment(Api<Deployment>),
    Secret(Api<Secret>),
    Namespace(Api<Namespace>),
    Dynamic(Api<DynamicObject>, #[allow(dead_code)] ApiResource),
}

impl ResourceApi {
    pub fn new(client: Client, resource_type: &ResourceType, namespace: Option<&str>) -> Self {
        match resource_type {
            ResourceType::All => {
                panic!("ResourceApi::new() should not be called with ResourceType::All. Use get_all command instead.");
            }
            ResourceType::ConfigMap => {
                let api = if let Some(ns) = namespace {
                    Api::namespaced(client, ns)
                } else {
                    Api::default_namespaced(client)
                };
                ResourceApi::ConfigMap(api)
            }
            ResourceType::Pod => {
                let api = if let Some(ns) = namespace {
                    Api::namespaced(client, ns)
                } else {
                    Api::default_namespaced(client)
                };
                ResourceApi::Pod(api)
            }
            ResourceType::Service => {
                let api = if let Some(ns) = namespace {
                    Api::namespaced(client, ns)
                } else {
                    Api::default_namespaced(client)
                };
                ResourceApi::Service(api)
            }
            ResourceType::Deployment => {
                let api = if let Some(ns) = namespace {
                    Api::namespaced(client, ns)
                } else {
                    Api::default_namespaced(client)
                };
                ResourceApi::Deployment(api)
            }
            ResourceType::Secret => {
                let api = if let Some(ns) = namespace {
                    Api::namespaced(client, ns)
                } else {
                    Api::default_namespaced(client)
                };
                ResourceApi::Secret(api)
            }
            ResourceType::Namespace => {
                let api = Api::all(client);
                ResourceApi::Namespace(api)
            }
            ResourceType::Dynamic(_) => {
                let api_resource = ApiResource {
                    group: resource_type.group(),
                    version: resource_type.api_version().split('/').last().unwrap_or("v1").to_string(),
                    api_version: resource_type.api_version(),
                    kind: resource_type.kind(),
                    plural: resource_type.plural(),
                };

                let api = if resource_type.is_namespaced() {
                    if let Some(ns) = namespace {
                        Api::namespaced_with(client, ns, &api_resource)
                    } else {
                        Api::default_namespaced_with(client, &api_resource)
                    }
                } else {
                    Api::all_with(client, &api_resource)
                };
                ResourceApi::Dynamic(api, api_resource)
            }
        }
    }
}
