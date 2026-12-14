use std::sync::{Arc, Mutex};

use rusqlite::{Connection, OptionalExtension};

use crate::{
    application::ports::{
        ApplicationError, NotificationRepository, SystemHealth, SystemHealthProvider,
        TaskCreationRepository, TaskRepository,
    },
    domain::{
        notification::{Notification, Severity},
        task::{Task, TaskStatus},
        value_objects::ProgressPercentage,
    },
};

#[derive(Clone)]
pub struct SqliteTaskRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteTaskRepository {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }
}

impl TaskRepository for SqliteTaskRepository {
    fn list_tasks(&self) -> Result<Vec<Task>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection.prepare(
            "SELECT id, title, description, category, progress, status, due_at FROM tasks ORDER BY COALESCE(datetime(due_at), '9999-12-31'), id",
        ).map_err(repository_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<String>>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<String>>(6)?,
                ))
            })
            .map_err(repository_error)?;

        rows.map(|row| {
            let (id, title, description, category, progress, status, due_at) =
                row.map_err(repository_error)?;
            let progress = u8::try_from(progress)
                .ok()
                .and_then(|value| ProgressPercentage::new(value).ok())
                .ok_or_else(|| {
                    ApplicationError::InvalidData(format!("task {id} has invalid progress"))
                })?;
            let status = parse_task_status(&status).ok_or_else(|| {
                ApplicationError::InvalidData(format!("task {id} has invalid status"))
            })?;
            Ok(Task {
                id,
                title,
                description,
                category,
                progress,
                status,
                due_at,
            })
        })
        .collect()
    }

    fn get_task(&self, id: &str) -> Result<Option<Task>, ApplicationError> {
        Ok(self.list_tasks()?.into_iter().find(|task| task.id == id))
    }

    fn save_task(&self, task: &Task) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let changed = connection.execute(
            "UPDATE tasks SET title = ?1, description = ?2, category = ?3, progress = ?4, status = ?5, due_at = ?6, updated_at = CURRENT_TIMESTAMP WHERE id = ?7",
            rusqlite::params![task.title, task.description, task.category, task.progress.value(), task_status_value(task.status), task.due_at, task.id],
        ).map_err(repository_error)?;
        if changed == 0 {
            return Err(ApplicationError::NotFound);
        }
        Ok(())
    }
}

impl TaskCreationRepository for SqliteTaskRepository {
    fn create_task_with_notification(
        &self,
        task: &Task,
        notification: &Notification,
    ) -> Result<(), ApplicationError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction().map_err(repository_error)?;
        transaction.execute(
            "INSERT INTO tasks (id, title, description, category, progress, status, due_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![task.id, task.title, task.description, task.category, task.progress.value(), task_status_value(task.status), task.due_at],
        ).map_err(repository_error)?;
        transaction.execute(
            "INSERT INTO notifications (id, title, message, severity, is_read, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![notification.id, notification.title, notification.message, severity_value(notification.severity), notification.is_read, notification.created_at],
        ).map_err(repository_error)?;
        transaction.commit().map_err(repository_error)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct SqliteNotificationRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteNotificationRepository {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }
}

impl NotificationRepository for SqliteNotificationRepository {
    fn list_notifications(&self) -> Result<Vec<Notification>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection.prepare(
            "SELECT id, title, message, severity, is_read, created_at FROM notifications ORDER BY datetime(created_at) DESC, id",
        ).map_err(repository_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, bool>(4)?,
                    row.get::<_, String>(5)?,
                ))
            })
            .map_err(repository_error)?;

        rows.map(|row| {
            let (id, title, message, severity, is_read, created_at) =
                row.map_err(repository_error)?;
            let severity = parse_severity(&severity).ok_or_else(|| {
                ApplicationError::InvalidData(format!("notification {id} has invalid severity"))
            })?;
            Ok(Notification {
                id,
                title,
                message,
                severity,
                is_read,
                created_at,
            })
        })
        .collect()
    }

    fn mark_all_read(&self) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        connection
            .execute("UPDATE notifications SET is_read = 1 WHERE is_read = 0", [])
            .map_err(repository_error)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct SqliteSystemHealthProvider {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteSystemHealthProvider {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }
}

impl SystemHealthProvider for SqliteSystemHealthProvider {
    fn get_health(&self) -> Result<SystemHealth, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let integrity: String = connection
            .query_row("PRAGMA quick_check", [], |row| row.get(0))
            .map_err(repository_error)?;
        let available = integrity == "ok";
        let last_backup = if available {
            connection.query_row(
                "SELECT completed_at FROM backups WHERE status = 'completed' ORDER BY datetime(completed_at) DESC LIMIT 1",
                [], |row| row.get(0),
            ).optional().map_err(repository_error)?
        } else {
            None
        };
        Ok(SystemHealth {
            database_status: if available {
                "available"
            } else {
                "unavailable"
            }
            .into(),
            last_backup,
            app_version: env!("CARGO_PKG_VERSION").into(),
        })
    }
}

fn lock_connection(
    connection: &Arc<Mutex<Connection>>,
) -> Result<std::sync::MutexGuard<'_, Connection>, ApplicationError> {
    connection
        .lock()
        .map_err(|_| ApplicationError::Repository("database connection lock is unavailable".into()))
}

fn repository_error(error: rusqlite::Error) -> ApplicationError {
    ApplicationError::Repository(error.to_string())
}

fn parse_task_status(value: &str) -> Option<TaskStatus> {
    match value {
        "not_started" => Some(TaskStatus::NotStarted),
        "in_progress" => Some(TaskStatus::InProgress),
        "completed" => Some(TaskStatus::Completed),
        "overdue" => Some(TaskStatus::Overdue),
        _ => None,
    }
}

fn parse_severity(value: &str) -> Option<Severity> {
    match value {
        "success" => Some(Severity::Success),
        "info" => Some(Severity::Info),
        "warning" => Some(Severity::Warning),
        "error" => Some(Severity::Error),
        _ => None,
    }
}

fn task_status_value(status: TaskStatus) -> &'static str {
    match status {
        TaskStatus::NotStarted => "not_started",
        TaskStatus::InProgress => "in_progress",
        TaskStatus::Completed => "completed",
        TaskStatus::Overdue => "overdue",
    }
}

fn severity_value(severity: Severity) -> &'static str {
    match severity {
        Severity::Success => "success",
        Severity::Info => "info",
        Severity::Warning => "warning",
        Severity::Error => "error",
    }
}

#[cfg(test)]
mod tests {
    use super::{SqliteNotificationRepository, SqliteSystemHealthProvider, SqliteTaskRepository};
    use crate::{
        application::ports::{
            NotificationRepository, SystemHealthProvider, TaskCreationRepository, TaskRepository,
        },
        domain::{
            notification::{Notification, Severity},
            task::Task,
            value_objects::ProgressPercentage,
        },
        infrastructure::persistence::encrypted_sqlite::EncryptedDatabase,
    };

    fn database() -> std::sync::Arc<std::sync::Mutex<rusqlite::Connection>> {
        EncryptedDatabase::open(":memory:", "repository-test-key")
            .unwrap()
            .into_shared_connection()
    }

    #[test]
    fn reads_tasks_and_notifications_from_sqlite() {
        let connection = database();
        {
            let connection = connection.lock().unwrap();
            connection.execute("INSERT INTO tasks (id, title, category, progress, status, due_at) VALUES ('t1', 'Prepare report', 'Reports', 45, 'in_progress', '2026-12-15T09:00:00')", []).unwrap();
            connection.execute("INSERT INTO notifications (id, title, message, severity, is_read, created_at) VALUES ('n1', 'Backup complete', 'Backup saved', 'success', 0, '2026-12-14 10:00:00')", []).unwrap();
        }

        let tasks = SqliteTaskRepository::new(connection.clone())
            .list_tasks()
            .unwrap();
        let notifications = SqliteNotificationRepository::new(connection)
            .list_notifications()
            .unwrap();

        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Prepare report");
        assert_eq!(tasks[0].progress.value(), 45);
        assert_eq!(tasks[0].due_at.as_deref(), Some("2026-12-15T09:00:00"));
        assert_eq!(notifications.len(), 1);
        assert_eq!(notifications[0].message, "Backup saved");
        assert!(!notifications[0].is_read);
    }

    #[test]
    fn creates_task_and_notification_atomically_and_updates_progress() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("tasks.sqlite3");
        let connection = EncryptedDatabase::open(&path, "task-creation-reopen-test-key")
            .unwrap()
            .into_shared_connection();
        let repository = SqliteTaskRepository::new(connection.clone());
        let now = chrono::NaiveDate::from_ymd_opt(2026, 12, 14)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();
        let task = Task::create(
            "task-write".into(),
            "Write report".into(),
            Some("Quarterly report".into()),
            "Reports".into(),
            None,
            now,
        )
        .unwrap();
        let notification = Notification {
            id: "notice-write".into(),
            title: "Nova tarefa criada".into(),
            message: "Write report foi adicionada às tarefas.".into(),
            severity: Severity::Info,
            is_read: false,
            created_at: "2026-12-14 12:00:00".into(),
        };

        repository
            .create_task_with_notification(&task, &notification)
            .unwrap();
        assert_eq!(
            repository.get_task("task-write").unwrap(),
            Some(task.clone())
        );
        let mut updated = task;
        updated.update_progress_at(ProgressPercentage::new(100).unwrap(), now);
        repository.save_task(&updated).unwrap();

        drop(repository);
        drop(connection);
        let connection = EncryptedDatabase::open(&path, "task-creation-reopen-test-key")
            .unwrap()
            .into_shared_connection();
        let repository = SqliteTaskRepository::new(connection.clone());

        assert_eq!(
            repository.get_task("task-write").unwrap().unwrap().status,
            crate::domain::task::TaskStatus::Completed
        );
        let notifications = SqliteNotificationRepository::new(connection)
            .list_notifications()
            .unwrap();
        assert_eq!(notifications.len(), 1);
        assert_eq!(notifications[0].severity, Severity::Info);
    }

    #[test]
    fn failed_notification_insert_rolls_back_task_insert() {
        let connection = database();
        connection.lock().unwrap().execute(
            "INSERT INTO notifications (id, title, message, severity) VALUES ('duplicate', 'Existing', 'Existing', 'info')",
            [],
        ).unwrap();
        let repository = SqliteTaskRepository::new(connection);
        let now = chrono::Local::now().naive_local();
        let task = Task::create(
            "task-rollback".into(),
            "Will roll back".into(),
            None,
            "Other".into(),
            None,
            now,
        )
        .unwrap();
        let notification = Notification {
            id: "duplicate".into(),
            title: "Duplicate".into(),
            message: "Should fail".into(),
            severity: Severity::Info,
            is_read: false,
            created_at: "2026-12-14 12:00:00".into(),
        };

        assert!(repository
            .create_task_with_notification(&task, &notification)
            .is_err());
        assert_eq!(repository.get_task("task-rollback").unwrap(), None);
    }

    #[test]
    fn mark_all_read_persists_and_health_reads_database_and_backup() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("dashboard.sqlite3");
        let connection = EncryptedDatabase::open(&path, "repository-persistence-test-key")
            .unwrap()
            .into_shared_connection();
        {
            let connection = connection.lock().unwrap();
            connection.execute("INSERT INTO notifications (id, title, message, severity, is_read) VALUES ('n1', 'Alert', 'Details', 'warning', 0)", []).unwrap();
            connection.execute("INSERT INTO backups (id, completed_at, status) VALUES ('b1', '2026-12-14 02:15:00', 'completed')", []).unwrap();
        }
        let repository = SqliteNotificationRepository::new(connection.clone());
        repository.mark_all_read().unwrap();
        drop(repository);
        drop(connection);

        let connection = EncryptedDatabase::open(&path, "repository-persistence-test-key")
            .unwrap()
            .into_shared_connection();
        let repository = SqliteNotificationRepository::new(connection.clone());
        let listed = repository.list_notifications().unwrap();
        let health = SqliteSystemHealthProvider::new(connection)
            .get_health()
            .unwrap();

        assert!(listed[0].is_read);
        assert_eq!(health.database_status, "available");
        assert_eq!(health.last_backup.as_deref(), Some("2026-12-14 02:15:00"));
    }
}
