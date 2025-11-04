use crate::error::Result;
use k8s_openapi::api::core::v1::ConfigMap;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::ObjectMeta;
use kube::api::{DeleteParams, ListParams, Patch, PatchParams, PostParams};
use kube::{Api, Client};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::BTreeMap;

pub async fn crud_example(client: Client, namespace: &str) -> Result<()> {
    let api: Api<ConfigMap> = Api::namespaced(client, namespace);

    let cm = ConfigMap {
        metadata: ObjectMeta {
            name: Some("my-config".to_string()),
            ..Default::default()
        },
        data: Some(BTreeMap::from([("key".to_string(), "value".to_string())])),
        ..Default::default()
    };
    let _created = api.create(&PostParams::default(), &cm).await?;

    let fetched = api.get("my-config").await?;

    let lp = ListParams::default().labels("app=myapp");
    let _list = api.list(&lp).await?;

    let mut updated = fetched.clone();
    if let Some(ref mut data) = updated.data {
        data.insert("key2".to_string(), "value2".to_string());
    }
    api.replace("my-config", &PostParams::default(), &updated)
        .await?;

    api.delete("my-config", &DeleteParams::default()).await?;

    Ok(())
}

pub async fn create_resource<K>(
    api: &Api<K>,
    resource: &K,
) -> Result<K>
where
    K: Clone + DeserializeOwned + Serialize + std::fmt::Debug,
{
    Ok(api.create(&PostParams::default(), resource).await?)
}

pub async fn get_resource<K>(api: &Api<K>, name: &str) -> Result<K>
where
    K: Clone + DeserializeOwned + std::fmt::Debug,
{
    Ok(api.get(name).await?)
}

pub async fn list_resources<K>(
    api: &Api<K>,
    list_params: &ListParams,
) -> Result<kube::api::ObjectList<K>>
where
    K: Clone + DeserializeOwned + std::fmt::Debug,
{
    Ok(api.list(list_params).await?)
}

pub async fn update_resource<K>(
    api: &Api<K>,
    name: &str,
    resource: &K,
) -> Result<K>
where
    K: Clone + DeserializeOwned + Serialize + std::fmt::Debug,
{
    Ok(api.replace(name, &PostParams::default(), resource).await?)
}

pub async fn delete_resource<K>(
    api: &Api<K>,
    name: &str,
) -> Result<()>
where
    K: Clone + DeserializeOwned + std::fmt::Debug,
{
    api.delete(name, &DeleteParams::default()).await?;
    Ok(())
}

pub async fn patch_resource<K, P>(
    api: &Api<K>,
    name: &str,
    patch: &Patch<P>,
    patch_params: &PatchParams,
) -> Result<K>
where
    K: Clone + DeserializeOwned + std::fmt::Debug,
    P: Serialize + std::fmt::Debug,
{
    Ok(api.patch(name, patch_params, patch).await?)
}
