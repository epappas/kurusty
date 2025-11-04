pub mod client;
pub mod config;
pub mod error;
pub mod informer;
pub mod selectors;
pub mod serialization;
pub mod workqueue;

pub use client::*;
pub use config::*;
pub use error::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_is_not_found() {
        let err = KurustyError::NotFound("test".to_string());
        assert!(err.is_not_found());
        assert!(!err.is_conflict());
    }

    #[test]
    fn test_error_is_conflict() {
        let err = KurustyError::Conflict("test".to_string());
        assert!(err.is_conflict());
        assert!(!err.is_not_found());
    }

    #[test]
    fn test_error_is_already_exists() {
        let err = KurustyError::AlreadyExists("test".to_string());
        assert!(err.is_already_exists());
        assert!(!err.is_not_found());
    }
}
