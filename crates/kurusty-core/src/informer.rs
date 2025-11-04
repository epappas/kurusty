use crate::error::Result;
use futures::StreamExt;
use kube::runtime::watcher;
use kube::{Api, ResourceExt};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tokio::time::{interval, Duration};

pub struct Informer<K>
where
    K: Clone + ResourceExt + 'static,
{
    cache: Arc<RwLock<HashMap<String, K>>>,
    on_add: Option<Arc<dyn Fn(&K) + Send + Sync>>,
    on_update: Option<Arc<dyn Fn(&K, &K) + Send + Sync>>,
    on_delete: Option<Arc<dyn Fn(&K) + Send + Sync>>,
}

impl<K> Informer<K>
where
    K: Clone + ResourceExt + DeserializeOwned + Send + Sync + std::fmt::Debug + 'static,
{
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
            on_add: None,
            on_update: None,
            on_delete: None,
        }
    }

    pub fn on_add<F>(mut self, f: F) -> Self
    where
        F: Fn(&K) + Send + Sync + 'static,
    {
        self.on_add = Some(Arc::new(f));
        self
    }

    pub fn on_update<F>(mut self, f: F) -> Self
    where
        F: Fn(&K, &K) + Send + Sync + 'static,
    {
        self.on_update = Some(Arc::new(f));
        self
    }

    pub fn on_delete<F>(mut self, f: F) -> Self
    where
        F: Fn(&K) + Send + Sync + 'static,
    {
        self.on_delete = Some(Arc::new(f));
        self
    }

    pub fn list(&self) -> Vec<K> {
        self.cache.read().unwrap().values().cloned().collect()
    }

    pub fn get(&self, key: &str) -> Option<K> {
        self.cache.read().unwrap().get(key).cloned()
    }

    pub async fn run(
        &self,
        api: Api<K>,
        resync_period: Duration,
    ) -> Result<()> {
        let cache = self.cache.clone();
        let config = watcher::Config::default();
        let mut watcher_stream = watcher(api, config).boxed();
        let mut resync_timer = interval(resync_period);

        loop {
            tokio::select! {
                Some(event) = watcher_stream.next() => {
                    match event? {
                        watcher::Event::Apply(obj) => {
                            let key = obj.name_any();
                            let mut cache = cache.write().unwrap();

                            if let Some(old) = cache.get(&key) {
                                if let Some(ref handler) = self.on_update {
                                    handler(old, &obj);
                                }
                            } else if let Some(ref handler) = self.on_add {
                                handler(&obj);
                            }

                            cache.insert(key, obj);
                        }
                        watcher::Event::Delete(obj) => {
                            let key = obj.name_any();
                            cache.write().unwrap().remove(&key);

                            if let Some(ref handler) = self.on_delete {
                                handler(&obj);
                            }
                        }
                        watcher::Event::Init => {
                            tracing::debug!("Watcher initialization started");
                        }
                        watcher::Event::InitApply(obj) => {
                            let key = obj.name_any();
                            cache.write().unwrap().insert(key, obj);
                        }
                        watcher::Event::InitDone => {
                            tracing::debug!("Watcher initialization complete");
                        }
                    }
                }
                _ = resync_timer.tick() => {
                    tracing::debug!("Resync triggered");
                }
            }
        }
    }
}

impl<K> Default for Informer<K>
where
    K: Clone + ResourceExt + DeserializeOwned + Send + Sync + std::fmt::Debug + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}
