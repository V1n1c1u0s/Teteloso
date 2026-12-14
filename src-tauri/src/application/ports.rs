use crate::domain::{notification::Notification, task::Task};

pub trait TaskRepository {
    fn list_tasks(&self) -> Result<Vec<Task>, ApplicationError>;
    fn get_task(&self, id: &str) -> Result<Option<Task>, ApplicationError>;
    fn save_task(&self, task: &Task) -> Result<(), ApplicationError>;
}

pub trait TaskCreationRepository {
    fn create_task_with_notification(
        &self,
        task: &Task,
        notification: &Notification,
    ) -> Result<(), ApplicationError>;
}

pub trait NotificationRepository {
    fn list_notifications(&self) -> Result<Vec<Notification>, ApplicationError>;
    fn mark_all_read(&self) -> Result<(), ApplicationError>;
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
    #[error("stored data is invalid: {0}")]
    InvalidData(String),
    #[error("task was not found")]
    NotFound,
}
