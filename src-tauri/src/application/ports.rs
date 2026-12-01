use crate::domain::{notification::Notification, task::Task};

pub trait TaskRepository {
    fn list_tasks(&self) -> Result<Vec<Task>, ApplicationError>;
}

pub trait NotificationRepository {
    fn list_notifications(&self) -> Result<Vec<Notification>, ApplicationError>;
}

pub trait SystemHealthProvider {
    fn get_health(&self) -> Result<SystemHealth, ApplicationError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemHealth {
    pub database_status: String,
    pub last_backup: Option<String>,
    pub app_version: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ApplicationError {
    #[error("repository operation failed: {0}")]
    Repository(String),
}
