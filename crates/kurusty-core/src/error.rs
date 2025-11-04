use thiserror::Error;

#[derive(Error, Debug)]
pub enum KurustyError {
    #[error("Kubernetes API error: {0}")]
    Kube(kube::Error),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Resource already exists: {0}")]
    AlreadyExists(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Channel send error")]
    ChannelSend,

    #[error("Join error: {0}")]
    Join(#[from] tokio::task::JoinError),

    #[error("Kubeconfig error: {0}")]
    KubeconfigError(String),

    #[error("Infer config error: {0}")]
    InferConfigError(String),

    #[error("Watcher error: {0}")]
    WatcherError(String),
}

pub type Result<T> = std::result::Result<T, KurustyError>;

impl KurustyError {
    pub fn is_not_found(&self) -> bool {
        matches!(self, KurustyError::NotFound(_))
    }

    pub fn is_conflict(&self) -> bool {
        matches!(self, KurustyError::Conflict(_))
    }

    pub fn is_already_exists(&self) -> bool {
        matches!(self, KurustyError::AlreadyExists(_))
    }
}

impl From<kube::Error> for KurustyError {
    fn from(err: kube::Error) -> Self {
        match &err {
            kube::Error::Api(api_err) => match api_err.code {
                404 => KurustyError::NotFound(api_err.message.clone()),
                409 => KurustyError::Conflict(api_err.message.clone()),
                422 => KurustyError::AlreadyExists(api_err.message.clone()),
                _ => KurustyError::Kube(err),
            },
            _ => KurustyError::Kube(err),
        }
    }
}

impl<T> From<tokio::sync::mpsc::error::SendError<T>> for KurustyError {
    fn from(_: tokio::sync::mpsc::error::SendError<T>) -> Self {
        KurustyError::ChannelSend
    }
}

impl From<kube::config::KubeconfigError> for KurustyError {
    fn from(err: kube::config::KubeconfigError) -> Self {
        KurustyError::KubeconfigError(err.to_string())
    }
}

impl From<kube::config::InferConfigError> for KurustyError {
    fn from(err: kube::config::InferConfigError) -> Self {
        KurustyError::InferConfigError(err.to_string())
    }
}

impl From<kube::runtime::watcher::Error> for KurustyError {
    fn from(err: kube::runtime::watcher::Error) -> Self {
        KurustyError::WatcherError(err.to_string())
    }
}
