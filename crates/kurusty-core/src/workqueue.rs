use crate::error::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::time::Duration;

#[derive(Clone)]
struct WorkItem {
    key: String,
    #[allow(dead_code)]
    retry_count: usize,
}

#[derive(Clone)]
pub struct WorkQueue {
    tx: mpsc::UnboundedSender<WorkItem>,
    retry_counts: Arc<Mutex<HashMap<String, usize>>>,
    max_retries: usize,
}

impl WorkQueue {
    pub fn new(max_retries: usize) -> Self {
        let (tx, _rx) = mpsc::unbounded_channel();
        Self {
            tx,
            retry_counts: Arc::new(Mutex::new(HashMap::new())),
            max_retries,
        }
    }

    pub fn add(&self, key: String) -> Result<()> {
        self.tx.send(WorkItem { key, retry_count: 0 })?;
        Ok(())
    }

    pub fn add_rate_limited(&self, key: String) {
        let retry_count = {
            let mut counts = self.retry_counts.lock().unwrap();
            let count = counts.entry(key.clone()).or_insert(0);
            *count += 1;
            *count
        };

        if retry_count <= self.max_retries {
            let delay = 2_u64.pow(retry_count.saturating_sub(1) as u32) * 500;
            let tx = self.tx.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(delay)).await;
                let _ = tx.send(WorkItem { key, retry_count });
            });
        }
    }

    pub fn forget(&self, key: &str) {
        self.retry_counts.lock().unwrap().remove(key);
    }

    pub fn num_requeues(&self, key: &str) -> usize {
        self.retry_counts
            .lock()
            .unwrap()
            .get(key)
            .copied()
            .unwrap_or(0)
    }

    pub async fn run_workers<F, Fut>(
        &mut self,
        num_workers: usize,
        handler: F,
    ) -> Result<()>
    where
        F: Fn(String) -> Fut + Send + Sync + Clone + 'static,
        Fut: std::future::Future<Output = Result<()>> + Send + 'static,
    {
        let (tx, rx) = mpsc::unbounded_channel::<WorkItem>();
        self.tx = tx;
        let rx = Arc::new(Mutex::new(rx));

        let mut handles = vec![];

        for worker_id in 0..num_workers {
            let rx = Arc::clone(&rx);
            let handler = handler.clone();
            let queue = self.clone();

            let handle = tokio::spawn(async move {
                loop {
                    let item = {
                        let mut rx_guard = rx.lock().unwrap();
                        rx_guard.blocking_recv()
                    };

                    match item {
                        Some(work_item) => {
                            tracing::debug!(
                                "Worker {} processing: {}",
                                worker_id,
                                work_item.key
                            );
                            match handler(work_item.key.clone()).await {
                                Ok(_) => {
                                    queue.forget(&work_item.key);
                                }
                                Err(e) => {
                                    tracing::error!(
                                        "Worker {} error processing {}: {}",
                                        worker_id,
                                        work_item.key,
                                        e
                                    );
                                    if queue.num_requeues(&work_item.key) < queue.max_retries {
                                        queue.add_rate_limited(work_item.key);
                                    } else {
                                        tracing::error!(
                                            "Max retries exceeded for {}",
                                            work_item.key
                                        );
                                        queue.forget(&work_item.key);
                                    }
                                }
                            }
                        }
                        None => break,
                    }
                }
            });

            handles.push(handle);
        }

        for handle in handles {
            handle.await?;
        }

        Ok(())
    }
}
