use crate::domain::{
    calendar_event::CalendarEvent, notification::Notification, task::Task,
    value_objects::DomainError,
};

pub trait TaskRepository {
    fn list_tasks(&self) -> Result<Vec<Task>, ApplicationError>;
    fn get_task(&self, id: &str) -> Result<Option<Task>, ApplicationError>;
    fn save_task(&self, task: &Task) -> Result<(), ApplicationError>;
    fn save_task_at(&self, task: &Task, _recorded_at: &str) -> Result<(), ApplicationError> {
        self.save_task(task)
    }
    fn delete_task(&self, _id: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::NotFound)
    }
    fn list_history(&self) -> Result<Vec<TaskHistoryEntry>, ApplicationError> {
        Ok(Vec::new())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskHistoryEntry {
    pub status: String,
    pub recorded_at: String,
}

pub trait CalendarEventRepository {
    fn list_events(&self) -> Result<Vec<CalendarEvent>, ApplicationError>;
    fn insert_event(&self, event: &CalendarEvent) -> Result<(), ApplicationError>;
    fn save_event(&self, event: &CalendarEvent) -> Result<(), ApplicationError>;
    fn delete_event(&self, id: &str) -> Result<(), ApplicationError>;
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
    fn mark_read(&self, id: &str) -> Result<(), ApplicationError>;
    fn delete_notification(&self, id: &str) -> Result<(), ApplicationError>;
    fn insert_notification(&self, _notification: &Notification) -> Result<(), ApplicationError> {
        Ok(())
    }
    fn record_reminder_once(
        &self,
        _dedup_key: &str,
        _notification: &Notification,
    ) -> Result<bool, ApplicationError> {
        Ok(false)
    }
}

pub trait PreferenceRepository {
    fn get_reminders_enabled(&self) -> Result<bool, ApplicationError>;
    fn set_reminders_enabled(&self, enabled: bool) -> Result<(), ApplicationError>;
    fn get_minimize_to_tray(&self) -> Result<bool, ApplicationError>;
    fn set_minimize_to_tray(&self, enabled: bool) -> Result<(), ApplicationError>;
}

pub trait NativeNotificationDispatcher {
    fn send(&self, title: &str, body: &str) -> Result<(), ApplicationError>;
}

pub trait SystemHealthProvider {
    fn get_health(&self) -> Result<SystemHealth, ApplicationError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupRecord {
    pub id: String,
    pub completed_at: String,
    pub status: String,
    pub file_name: String,
}

pub trait BackupRepository {
    fn create_encrypted_backup(
        &self,
        passphrase: &str,
        completed_at: &str,
    ) -> Result<BackupRecord, ApplicationError>;
    fn list_backups(&self) -> Result<Vec<BackupRecord>, ApplicationError>;
    fn last_completed_backup_at(&self) -> Result<Option<String>, ApplicationError> {
        Ok(self
            .list_backups()?
            .into_iter()
            .filter(|record| record.status == "completed")
            .map(|record| record.completed_at)
            .max())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemHealth {
    pub database_status: String,
    pub last_backup: Option<String>,
    pub app_version: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ApplicationError {
    #[error("validation failed: {0}")]
    Validation(#[from] DomainError),
    #[error("repository operation failed: {0}")]
    Repository(String),
    #[error("stored data is invalid: {0}")]
    InvalidData(String),
    #[error("task was not found")]
    NotFound,
    #[error("OS notification permission is denied")]
    NotificationPermissionDenied,
    #[error("native notification delivery failed: {0}")]
    NotificationDelivery(String),
}
