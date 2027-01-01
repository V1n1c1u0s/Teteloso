use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

use parking_lot::{Mutex, MutexGuard};
use rusqlite::{params, Connection, OptionalExtension};

use crate::{
    application::{
        ports::{
            ApplicationError, BackupRecord, BackupRepository, CalendarEventRepository,
            NotificationRepository, PreferenceRepository, SystemHealth, SystemHealthProvider,
            TaskCreationRepository, TaskHistoryEntry, TaskRepository,
        },
        use_cases::check_backup_cooldown,
    },
    domain::{
        calendar_event::CalendarEvent,
        notification::{Notification, Severity},
        task::{Task, TaskPriority, TaskStatus},
        time::{format_utc_rfc3339, now_utc, parse_timestamp_utc},
        value_objects::ProgressPercentage,
    },
    infrastructure::persistence::encrypted_sqlite::{
        ensure_private_directory, export_encrypted_sqlite_snapshot,
    },
};

const HEALTH_CACHE_TTL: Duration = Duration::from_secs(300);

#[derive(Clone, Default)]
pub struct HealthCheckCache {
    cached: Arc<Mutex<Option<(Instant, bool)>>>,
    quick_check_runs: Arc<AtomicUsize>,
}

impl HealthCheckCache {
    pub fn quick_check_runs(&self) -> usize {
        self.quick_check_runs.load(Ordering::SeqCst)
    }
}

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
    fn list_history(&self) -> Result<Vec<TaskHistoryEntry>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection
            .prepare("SELECT status, recorded_at FROM task_history ORDER BY recorded_at")
            .map_err(repository_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(TaskHistoryEntry {
                    status: row.get(0)?,
                    recorded_at: row.get(1)?,
                })
            })
            .map_err(repository_error)?;
        rows.map(|row| row.map_err(repository_error)).collect()
    }

    fn list_tasks(&self) -> Result<Vec<Task>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection.prepare(
            "SELECT id, title, description, category, progress, status, due_at, priority,
                    COALESCE((SELECT group_concat(tag, char(31)) FROM task_tags WHERE task_id = tasks.id), '')
             FROM tasks ORDER BY COALESCE(datetime(due_at), '9999-12-31'), id",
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
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                ))
            })
            .map_err(repository_error)?;

        rows.map(|row| {
            let (id, title, description, category, progress, status, due_at, priority, tags) =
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
            let priority = parse_task_priority(&priority).ok_or_else(|| {
                ApplicationError::InvalidData(format!("task {id} has invalid priority"))
            })?;
            Ok(Task {
                id,
                title,
                description,
                category,
                progress,
                status,
                due_at,
                priority,
                tags: if tags.is_empty() {
                    Vec::new()
                } else {
                    tags.split('\u{1f}').map(str::to_owned).collect()
                },
            })
        })
        .collect()
    }

    fn get_task(&self, id: &str) -> Result<Option<Task>, ApplicationError> {
        Ok(self.list_tasks()?.into_iter().find(|task| task.id == id))
    }

    fn save_task(&self, task: &Task) -> Result<(), ApplicationError> {
        self.save_task_at(task, &format_utc_rfc3339(now_utc()))
    }

    fn save_task_at(&self, task: &Task, recorded_at: &str) -> Result<(), ApplicationError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction().map_err(repository_error)?;
        let changed = transaction.execute(
            "UPDATE tasks SET title = ?1, description = ?2, category = ?3, progress = ?4, status = ?5, due_at = ?6, priority = ?7, updated_at = ?8 WHERE id = ?9",
            rusqlite::params![task.title, task.description, task.category, task.progress.value(), task_status_value(task.persisted_status()), task.due_at, task_priority_value(task.priority), recorded_at, task.id],
        ).map_err(repository_error)?;
        if changed == 0 {
            return Err(ApplicationError::NotFound);
        }
        transaction
            .execute("DELETE FROM task_tags WHERE task_id = ?1", [&task.id])
            .map_err(repository_error)?;
        for tag in &task.tags {
            transaction
                .execute(
                    "INSERT INTO task_tags (task_id, tag) VALUES (?1, ?2)",
                    rusqlite::params![task.id, tag],
                )
                .map_err(repository_error)?;
        }
        transaction.execute(
            "INSERT INTO task_history (id, task_id, progress, status, recorded_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![uuid::Uuid::new_v4().to_string(), task.id, task.progress.value(), task_status_value(task.status), recorded_at],
        ).map_err(repository_error)?;
        transaction.commit().map_err(repository_error)?;
        Ok(())
    }

    fn delete_task(&self, id: &str) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let changed = connection
            .execute("DELETE FROM tasks WHERE id = ?1", [id])
            .map_err(repository_error)?;
        if changed == 0 {
            return Err(ApplicationError::NotFound);
        }
        Ok(())
    }
}

#[derive(Clone)]
pub struct SqliteCalendarEventRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqliteCalendarEventRepository {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }
}

impl CalendarEventRepository for SqliteCalendarEventRepository {
    fn list_events(&self) -> Result<Vec<CalendarEvent>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection.prepare("SELECT id, title, category, description, starts_at, ends_at, reminder_minutes FROM calendar_events ORDER BY starts_at, id").map_err(repository_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok(CalendarEvent {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    category: row.get(2)?,
                    description: row.get(3)?,
                    starts_at: row.get(4)?,
                    ends_at: row.get(5)?,
                    reminder_minutes: row.get(6)?,
                })
            })
            .map_err(repository_error)?;
        rows.map(|row| row.map_err(repository_error)).collect()
    }

    fn insert_event(&self, event: &CalendarEvent) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        connection.execute("INSERT INTO calendar_events (id, title, category, description, starts_at, ends_at, reminder_minutes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", rusqlite::params![event.id, event.title, event.category, event.description, event.starts_at, event.ends_at, event.reminder_minutes]).map_err(repository_error)?;
        Ok(())
    }

    fn save_event(&self, event: &CalendarEvent) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let changed = connection.execute("UPDATE calendar_events SET title = ?1, category = ?2, description = ?3, starts_at = ?4, ends_at = ?5, reminder_minutes = ?6, updated_at = CURRENT_TIMESTAMP WHERE id = ?7", rusqlite::params![event.title, event.category, event.description, event.starts_at, event.ends_at, event.reminder_minutes, event.id]).map_err(repository_error)?;
        if changed == 0 {
            return Err(ApplicationError::NotFound);
        }
        Ok(())
    }

    fn delete_event(&self, id: &str) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let changed = connection
            .execute("DELETE FROM calendar_events WHERE id = ?1", [id])
            .map_err(repository_error)?;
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
            "INSERT INTO tasks (id, title, description, category, progress, status, due_at, priority, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
            rusqlite::params![task.id, task.title, task.description, task.category, task.progress.value(), task_status_value(task.persisted_status()), task.due_at, task_priority_value(task.priority), notification.created_at],
        ).map_err(repository_error)?;
        for tag in &task.tags {
            transaction
                .execute(
                    "INSERT INTO task_tags (task_id, tag) VALUES (?1, ?2)",
                    rusqlite::params![task.id, tag],
                )
                .map_err(repository_error)?;
        }
        transaction.execute(
            "INSERT INTO task_history (id, task_id, progress, status, recorded_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![uuid::Uuid::new_v4().to_string(), task.id, task.progress.value(), task_status_value(task.status), notification.created_at],
        ).map_err(repository_error)?;
        transaction.execute(
            "INSERT INTO notifications (id, title, message, category, severity, is_read, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![notification.id, notification.title, notification.message, notification.category, severity_value(notification.severity), notification.is_read, notification.created_at],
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
            "SELECT id, title, message, category, severity, is_read, created_at FROM notifications ORDER BY datetime(created_at) DESC, id",
        ).map_err(repository_error)?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, bool>(5)?,
                    row.get::<_, String>(6)?,
                ))
            })
            .map_err(repository_error)?;

        rows.map(|row| {
            let (id, title, message, category, severity, is_read, created_at) =
                row.map_err(repository_error)?;
            let severity = parse_severity(&severity).ok_or_else(|| {
                ApplicationError::InvalidData(format!("notification {id} has invalid severity"))
            })?;
            Ok(Notification {
                id,
                title,
                message,
                category,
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

    fn mark_read(&self, id: &str) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let changed = connection
            .execute("UPDATE notifications SET is_read = 1 WHERE id = ?1", [id])
            .map_err(repository_error)?;
        if changed == 0 {
            return Err(ApplicationError::NotFound);
        }
        Ok(())
    }

    fn delete_notification(&self, id: &str) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let changed = connection
            .execute("DELETE FROM notifications WHERE id = ?1", [id])
            .map_err(repository_error)?;
        if changed == 0 {
            return Err(ApplicationError::NotFound);
        }
        Ok(())
    }

    fn insert_notification(&self, notification: &Notification) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        connection
            .execute(
                "INSERT INTO notifications (id, title, message, category, severity, is_read, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    notification.id,
                    notification.title,
                    notification.message,
                    notification.category,
                    severity_value(notification.severity),
                    notification.is_read,
                    notification.created_at
                ],
            )
            .map_err(repository_error)?;
        Ok(())
    }

    fn record_reminder_once(
        &self,
        dedup_key: &str,
        notification: &Notification,
    ) -> Result<bool, ApplicationError> {
        let mut connection = lock_connection(&self.connection)?;
        let transaction = connection.transaction().map_err(repository_error)?;
        let inserted = transaction
            .execute(
                "INSERT OR IGNORE INTO delivered_reminders (dedup_key, delivered_at) VALUES (?1, ?2)",
                rusqlite::params![dedup_key, notification.created_at],
            )
            .map_err(repository_error)?;
        if inserted == 0 {
            return Ok(false);
        }
        transaction
            .execute(
                "INSERT INTO notifications (id, title, message, category, severity, is_read, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    notification.id,
                    notification.title,
                    notification.message,
                    notification.category,
                    severity_value(notification.severity),
                    notification.is_read,
                    notification.created_at
                ],
            )
            .map_err(repository_error)?;
        transaction.commit().map_err(repository_error)?;
        Ok(true)
    }
}

#[derive(Clone)]
pub struct SqlitePreferenceRepository {
    connection: Arc<Mutex<Connection>>,
}

impl SqlitePreferenceRepository {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self { connection }
    }
}

impl PreferenceRepository for SqlitePreferenceRepository {
    fn get_reminders_enabled(&self) -> Result<bool, ApplicationError> {
        self.get_bool_preference("reminders_enabled", true)
    }

    fn set_reminders_enabled(&self, enabled: bool) -> Result<(), ApplicationError> {
        self.set_bool_preference("reminders_enabled", enabled)
    }

    fn get_minimize_to_tray(&self) -> Result<bool, ApplicationError> {
        self.get_bool_preference("minimize_to_tray", true)
    }

    fn set_minimize_to_tray(&self, enabled: bool) -> Result<(), ApplicationError> {
        self.set_bool_preference("minimize_to_tray", enabled)
    }
}

impl SqlitePreferenceRepository {
    fn get_bool_preference(&self, key: &str, default: bool) -> Result<bool, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let stored: Option<String> = connection
            .query_row(
                "SELECT value FROM app_preferences WHERE key = ?1",
                [key],
                |row| row.get(0),
            )
            .optional()
            .map_err(repository_error)?;
        Ok(match stored.as_deref() {
            Some("true") => true,
            Some("false") => false,
            _ => default,
        })
    }

    fn set_bool_preference(&self, key: &str, value: bool) -> Result<(), ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        connection
            .execute(
                "INSERT INTO app_preferences (key, value) VALUES (?1, ?2)
                 ON CONFLICT(key) DO UPDATE SET value = excluded.value",
                rusqlite::params![key, if value { "true" } else { "false" }],
            )
            .map_err(repository_error)?;
        Ok(())
    }
}

#[derive(Clone)]
pub struct SqliteSystemHealthProvider {
    connection: Arc<Mutex<Connection>>,
    cache: HealthCheckCache,
}

impl SqliteSystemHealthProvider {
    pub fn new(connection: Arc<Mutex<Connection>>) -> Self {
        Self {
            connection,
            cache: HealthCheckCache::default(),
        }
    }

    pub fn with_cache(connection: Arc<Mutex<Connection>>, cache: HealthCheckCache) -> Self {
        Self { connection, cache }
    }
}

impl SystemHealthProvider for SqliteSystemHealthProvider {
    fn get_health(&self) -> Result<SystemHealth, ApplicationError> {
        let now = Instant::now();
        let cached_ok = {
            let guard = self.cache.cached.lock();
            guard
                .filter(|(checked_at, _)| now.duration_since(*checked_at) < HEALTH_CACHE_TTL)
                .map(|(_, ok)| ok)
        };

        let connection = lock_connection(&self.connection)?;
        let available = match cached_ok {
            Some(ok) => ok,
            None => {
                self.cache.quick_check_runs.fetch_add(1, Ordering::SeqCst);
                let integrity: String = connection
                    .query_row("PRAGMA quick_check", [], |row| row.get(0))
                    .map_err(repository_error)?;
                let ok = integrity == "ok";
                *self.cache.cached.lock() = Some((now, ok));
                ok
            }
        };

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

pub const MAX_RETAINED_BACKUPS: usize = 10;

#[derive(Clone)]
pub struct SqliteBackupRepository {
    connection: Arc<Mutex<Connection>>,
    backups_dir: PathBuf,
    max_retained_backups: usize,
}

impl SqliteBackupRepository {
    pub fn new(connection: Arc<Mutex<Connection>>, backups_dir: PathBuf) -> Self {
        Self::with_max_retained(connection, backups_dir, MAX_RETAINED_BACKUPS)
    }

    pub fn with_max_retained(
        connection: Arc<Mutex<Connection>>,
        backups_dir: PathBuf,
        max_retained_backups: usize,
    ) -> Self {
        Self {
            connection,
            backups_dir,
            max_retained_backups: max_retained_backups.max(1),
        }
    }
}

impl BackupRepository for SqliteBackupRepository {
    fn create_encrypted_backup(
        &self,
        passphrase: &str,
        completed_at: &str,
    ) -> Result<BackupRecord, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        if let Some(now) = parse_timestamp_utc(completed_at) {
            let last_completed = last_completed_backup_at_on(&connection)?;
            check_backup_cooldown(last_completed.as_deref(), now)?;
        }

        ensure_private_directory(&self.backups_dir)
            .map_err(|error| ApplicationError::Repository(error.to_string()))?;

        let backup_id = uuid::Uuid::new_v4().to_string();
        let short_id = &backup_id[..8];
        let stamp: String = completed_at
            .chars()
            .filter(|ch| ch.is_ascii_digit())
            .collect();
        let file_name = format!("teteloso-backup-{stamp}-{short_id}.sqlite3");
        let destination = self.backups_dir.join(&file_name);

        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(repository_error)?;

        if let Err(error) =
            export_encrypted_sqlite_snapshot(&connection, &destination, passphrase, version)
        {
            let _ = connection.execute(
                "INSERT INTO backups (id, completed_at, status, location) VALUES (?1, ?2, 'failed', ?3)",
                params![backup_id, completed_at, file_name],
            );
            return Err(ApplicationError::Repository(error.to_string()));
        }

        connection
            .execute(
                "INSERT INTO backups (id, completed_at, status, location) VALUES (?1, ?2, 'completed', ?3)",
                params![backup_id, completed_at, file_name],
            )
            .map_err(repository_error)?;

        prune_excess_backups(&connection, &self.backups_dir, self.max_retained_backups);

        Ok(BackupRecord {
            id: backup_id,
            completed_at: completed_at.to_owned(),
            status: "completed".into(),
            file_name,
        })
    }

    fn last_completed_backup_at(&self) -> Result<Option<String>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        last_completed_backup_at_on(&connection)
    }

    fn list_backups(&self) -> Result<Vec<BackupRecord>, ApplicationError> {
        let connection = lock_connection(&self.connection)?;
        let mut statement = connection
            .prepare(
                "SELECT id, completed_at, status, location FROM backups ORDER BY datetime(completed_at) DESC, rowid DESC LIMIT 10",
            )
            .map_err(repository_error)?;
        let rows = statement
            .query_map([], |row| {
                let raw_location: Option<String> = row.get(3)?;
                let file_name = raw_location
                    .as_deref()
                    .and_then(|loc| std::path::Path::new(loc).file_name())
                    .and_then(|name| name.to_str())
                    .unwrap_or("backup.sqlite3")
                    .to_owned();
                Ok(BackupRecord {
                    id: row.get(0)?,
                    completed_at: row.get(1)?,
                    status: row.get(2)?,
                    file_name,
                })
            })
            .map_err(repository_error)?;

        let mut records = Vec::new();
        for row in rows {
            records.push(row.map_err(repository_error)?);
        }
        Ok(records)
    }
}

fn lock_connection(
    connection: &Arc<Mutex<Connection>>,
) -> Result<MutexGuard<'_, Connection>, ApplicationError> {
    Ok(connection.lock())
}

fn last_completed_backup_at_on(
    connection: &Connection,
) -> Result<Option<String>, ApplicationError> {
    connection
        .query_row(
            "SELECT completed_at FROM backups WHERE status = 'completed' ORDER BY datetime(completed_at) DESC, rowid DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(repository_error)
}

/// Removes backup files and database history rows beyond `max_retained`, keeping the most recent
/// `max_retained` entries. Never follows symlinks and only touches safe basenames inside `backups_dir`.
fn prune_excess_backups(
    connection: &Connection,
    backups_dir: &std::path::Path,
    max_retained: usize,
) {
    let excess_rows: Vec<(String, Option<String>)> = match connection.prepare(
        "SELECT id, location FROM backups ORDER BY datetime(completed_at) DESC, rowid DESC LIMIT -1 OFFSET ?1",
    ) {
        Ok(mut stmt) => stmt
            .query_map(params![max_retained as i64], |row| Ok((row.get(0)?, row.get(1)?)))
            .ok()
            .map(|rows| rows.filter_map(Result::ok).collect())
            .unwrap_or_default(),
        Err(_) => return,
    };

    for (id, location) in excess_rows {
        if let Some(file_name) = location
            .as_deref()
            .and_then(|loc| std::path::Path::new(loc).file_name())
            .and_then(|name| name.to_str())
            .filter(|name| {
                name.starts_with("teteloso-backup-")
                    && name.ends_with(".sqlite3")
                    && !name.contains('/')
                    && !name.contains('\\')
            })
        {
            let candidate = backups_dir.join(file_name);
            remove_regular_file_and_sidecars(&candidate);
        }
        let _ = connection.execute("DELETE FROM backups WHERE id = ?1", params![id]);
    }
}

fn remove_regular_file_and_sidecars(path: &std::path::Path) {
    if std::fs::symlink_metadata(path)
        .is_ok_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
    {
        let _ = std::fs::remove_file(path);
    }
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let sidecar_path = std::path::Path::new(&sidecar);
        if std::fs::symlink_metadata(sidecar_path)
            .is_ok_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
        {
            let _ = std::fs::remove_file(sidecar_path);
        }
    }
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

fn parse_task_priority(value: &str) -> Option<TaskPriority> {
    match value {
        "high" => Some(TaskPriority::High),
        "medium" => Some(TaskPriority::Medium),
        "low" => Some(TaskPriority::Low),
        _ => None,
    }
}

fn task_priority_value(priority: TaskPriority) -> &'static str {
    match priority {
        TaskPriority::High => "high",
        TaskPriority::Medium => "medium",
        TaskPriority::Low => "low",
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
    use super::{
        SqliteBackupRepository, SqliteCalendarEventRepository, SqliteNotificationRepository,
        SqliteSystemHealthProvider, SqliteTaskRepository,
    };
    use crate::{
        application::{
            ports::{
                ApplicationError, CalendarEventRepository, NotificationRepository,
                SystemHealthProvider, TaskCreationRepository, TaskRepository,
            },
            use_cases::{CreateTask, CreateTaskInput},
        },
        domain::{
            calendar_event::CalendarEvent,
            notification::{Notification, Severity},
            task::{Task, TaskPriority},
            value_objects::ProgressPercentage,
        },
        infrastructure::persistence::encrypted_sqlite::EncryptedDatabase,
    };

    fn database() -> std::sync::Arc<parking_lot::Mutex<rusqlite::Connection>> {
        EncryptedDatabase::open(":memory:", "repository-test-key")
            .unwrap()
            .into_shared_connection()
    }

    #[test]
    fn reads_tasks_and_notifications_from_sqlite() {
        let connection = database();
        {
            let connection = connection.lock();
            connection.execute("INSERT INTO tasks (id, title, category, progress, status, due_at) VALUES ('t1', 'Prepare report', 'Reports', 45, 'in_progress', '2026-12-15T09:00:00Z')", []).unwrap();
            connection.execute("INSERT INTO notifications (id, title, message, severity, is_read, created_at) VALUES ('n1', 'Backup complete', 'Backup saved', 'success', 0, '2026-12-14T10:00:00Z')", []).unwrap();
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
        assert_eq!(tasks[0].due_at.as_deref(), Some("2026-12-15T09:00:00Z"));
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
        let now = crate::domain::time::parse_timestamp_utc("2026-12-14T12:00:00Z").unwrap();
        let task = Task::create(
            "task-write".into(),
            "Write report".into(),
            Some("Quarterly report".into()),
            "Reports".into(),
            None,
            now,
        )
        .unwrap()
        .with_metadata(TaskPriority::High, vec!["Sprint".into(), "Urgente".into()])
        .unwrap();
        let notification = Notification {
            id: "notice-write".into(),
            title: "Nova tarefa criada".into(),
            message: "Write report foi adicionada às tarefas.".into(),
            category: "Tarefas".into(),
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
        assert_eq!(repository.list_history().unwrap().len(), 1);
        let mut updated = task;
        updated.update_progress_at(ProgressPercentage::new(100).unwrap(), now);
        repository
            .save_task_at(&updated, "2026-12-14 13:00:00")
            .unwrap();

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
        let saved_task = repository.get_task("task-write").unwrap().unwrap();
        assert_eq!(saved_task.priority, TaskPriority::High);
        assert_eq!(saved_task.tags, vec!["Sprint", "Urgente"]);
        assert_eq!(repository.list_history().unwrap().len(), 2);
        let notifications = SqliteNotificationRepository::new(connection)
            .list_notifications()
            .unwrap();
        assert_eq!(notifications.len(), 1);
        assert_eq!(notifications[0].severity, Severity::Info);
    }

    #[test]
    fn calendar_events_persist_update_delete_and_sort() {
        let connection = database();
        let repository = SqliteCalendarEventRepository::new(connection);
        let event = CalendarEvent::create(
            "event-1".into(),
            "Reunião do Projeto".into(),
            "Trabalho".into(),
            None,
            "2025-05-24T14:00".into(),
            "2025-05-24T15:00".into(),
            Some(30),
        )
        .unwrap();
        repository.insert_event(&event).unwrap();
        assert_eq!(repository.list_events().unwrap(), vec![event.clone()]);
        let updated = CalendarEvent {
            title: "Reunião semanal".into(),
            ..event
        };
        repository.save_event(&updated).unwrap();
        assert_eq!(
            repository.list_events().unwrap()[0].title,
            "Reunião semanal"
        );
        repository.delete_event("event-1").unwrap();
        assert!(repository.list_events().unwrap().is_empty());
    }

    #[test]
    fn deleting_task_cascades_tags_and_history_but_keeps_notifications() {
        let connection = database();
        let repository = SqliteTaskRepository::new(connection.clone());
        let now = crate::domain::time::parse_timestamp_utc("2025-05-24T14:00:00Z").unwrap();
        let task = Task::create(
            "delete-me".into(),
            "Tarefa de teste".into(),
            None,
            "Trabalho".into(),
            None,
            now,
        )
        .unwrap()
        .with_metadata(TaskPriority::High, vec!["Urgente".into()])
        .unwrap();
        let notification = Notification {
            id: "keep-notice".into(),
            title: "Criada".into(),
            message: "Tarefa criada".into(),
            category: "Tarefas".into(),
            severity: Severity::Info,
            is_read: false,
            created_at: "2025-05-24T14:00:00Z".into(),
        };
        repository
            .create_task_with_notification(&task, &notification)
            .unwrap();
        repository.delete_task(&task.id).unwrap();
        let connection = connection.lock();
        let dependents: (i64, i64, i64) = connection.query_row(
            "SELECT (SELECT count(*) FROM tasks WHERE id = 'delete-me'), (SELECT count(*) FROM task_tags WHERE task_id = 'delete-me'), (SELECT count(*) FROM task_history WHERE task_id = 'delete-me')",
            [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        ).unwrap();
        let notices: i64 = connection
            .query_row(
                "SELECT count(*) FROM notifications WHERE id = 'keep-notice'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(dependents, (0, 0, 0));
        assert_eq!(notices, 1);
    }

    #[test]
    fn failed_notification_insert_rolls_back_task_insert() {
        let connection = database();
        connection.lock().execute(
            "INSERT INTO notifications (id, title, message, severity) VALUES ('duplicate', 'Existing', 'Existing', 'info')",
            [],
        ).unwrap();
        let repository = SqliteTaskRepository::new(connection);
        let now = crate::domain::time::now_utc();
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
            category: "Tarefas".into(),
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
            let connection = connection.lock();
            connection.execute("INSERT INTO notifications (id, title, message, severity, is_read) VALUES ('n1', 'Alert', 'Details', 'warning', 0)", []).unwrap();
            connection.execute("INSERT INTO backups (id, completed_at, status) VALUES ('b1', '2026-12-14 02:15:00', 'completed')", []).unwrap();
        }
        let repository = SqliteNotificationRepository::new(connection.clone());
        repository.mark_read("n1").unwrap();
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

    #[test]
    fn evaluates_due_reminders_and_overdue_tasks_once_per_schedule() {
        use super::SqlitePreferenceRepository;
        use crate::application::{
            ports::PreferenceRepository,
            use_cases::{
                CalendarEventInput, CreateCalendarEvent, EvaluateDueNotifications,
                UpdateTaskProgress,
            },
        };

        let connection = EncryptedDatabase::open(":memory:", "due-notifications-test-key")
            .unwrap()
            .into_shared_connection();
        let task_repo = SqliteTaskRepository::new(connection.clone());
        let event_repo = SqliteCalendarEventRepository::new(connection.clone());
        let notice_repo = SqliteNotificationRepository::new(connection.clone());
        let pref_repo = SqlitePreferenceRepository::new(connection.clone());

        assert!(pref_repo.get_reminders_enabled().unwrap());
        pref_repo.set_reminders_enabled(false).unwrap();
        assert!(!pref_repo.get_reminders_enabled().unwrap());
        pref_repo.set_reminders_enabled(true).unwrap();
        assert!(pref_repo.get_reminders_enabled().unwrap());

        assert!(pref_repo.get_minimize_to_tray().unwrap());
        pref_repo.set_minimize_to_tray(false).unwrap();
        assert!(!pref_repo.get_minimize_to_tray().unwrap());
        pref_repo.set_minimize_to_tray(true).unwrap();
        assert!(pref_repo.get_minimize_to_tray().unwrap());

        let day_one = crate::domain::time::parse_timestamp_utc("2025-05-24T10:00:00").unwrap();
        let overdue_task = Task::create(
            "t-overdue".into(),
            "Enviar relatório".into(),
            None,
            "Trabalho".into(),
            Some("2025-05-24T12:00:00".into()),
            day_one,
        )
        .unwrap();
        let due_soon_task = Task::create(
            "t-soon".into(),
            "Revisar código".into(),
            None,
            "Trabalho".into(),
            Some("2025-05-24T13:50:00".into()),
            day_one,
        )
        .unwrap();
        let initial_notice = Notification {
            id: "n-init-1".into(),
            title: "Criada".into(),
            message: "msg".into(),
            category: "Tarefas".into(),
            severity: Severity::Info,
            is_read: true,
            created_at: "2025-05-24T10:00:00".into(),
        };
        task_repo
            .create_task_with_notification(&overdue_task, &initial_notice)
            .unwrap();
        task_repo
            .create_task_with_notification(
                &due_soon_task,
                &Notification {
                    id: "n-init-2".into(),
                    ..initial_notice.clone()
                },
            )
            .unwrap();

        let created_event = CreateCalendarEvent::new(event_repo.clone())
            .execute_with_notification(
                CalendarEventInput {
                    title: "Daily".into(),
                    category: "Trabalho".into(),
                    description: Some("Alinhamento rápido da sprint".into()),
                    starts_at: "2025-05-24T14:00:00".into(),
                    ends_at: "2025-05-24T15:00:00".into(),
                    reminder_minutes: Some(30),
                },
                &notice_repo,
                day_one,
            )
            .unwrap();
        assert!(notice_repo
            .list_notifications()
            .unwrap()
            .iter()
            .any(|item| item.title == "Evento agendado • Trabalho"
                && item.message.contains("Daily")
                && item.message.contains("Lembrete 30 min antes")
                && item.category == "Agenda"));

        let check_time = crate::domain::time::parse_timestamp_utc("2025-05-24T13:35:00").unwrap();
        let evaluator = EvaluateDueNotifications::new(
            task_repo.clone(),
            event_repo.clone(),
            notice_repo.clone(),
        );
        let first_batch = evaluator.execute_at(check_time).unwrap();
        assert_eq!(first_batch.len(), 3);
        assert!(first_batch.iter().any(|n| n.severity == Severity::Error
            && n.title.contains("Tarefa atrasada")
            && n.message.contains("Enviar relatório")
            && n.message.contains("Progresso: 0%")));
        assert!(first_batch.iter().any(|n| n.severity == Severity::Warning
            && n.title.contains("Prazo em 15 min")
            && n.message.contains("Revisar código")));
        assert!(first_batch.iter().any(|n| n.category == "Agenda"
            && n.title == "Em 25 min: Daily"
            && n.message.contains("Trabalho • 14:00 – 15:00")
            && n.message.contains("Alinhamento rápido da sprint")));

        // Second run must NOT duplicate notifications, even if the user deletes one.
        notice_repo.delete_notification(&first_batch[0].id).unwrap();
        let second_batch = evaluator.execute_at(check_time).unwrap();
        assert!(second_batch.is_empty());

        // Rescheduling the event produces a new dedup key: it must not fire before the new trigger time, and fires once reached.
        let mut rescheduled = created_event;
        rescheduled.starts_at = "2025-05-24T14:15:00".into();
        rescheduled.ends_at = "2025-05-24T15:15:00".into();
        event_repo.save_event(&rescheduled).unwrap();
        assert!(evaluator.execute_at(check_time).unwrap().is_empty());
        let rescheduled_time =
            crate::domain::time::parse_timestamp_utc("2025-05-24T13:46:00").unwrap();
        let rescheduled_batch = evaluator.execute_at(rescheduled_time).unwrap();
        assert_eq!(rescheduled_batch.len(), 1);
        assert_eq!(rescheduled_batch[0].title, "Em 29 min: Daily");

        // Completing a task emits a success notification once with category and priority details.
        let (_, completed_notice) = UpdateTaskProgress::new(task_repo)
            .execute_at_with_notification("t-soon", 100, &notice_repo, check_time)
            .unwrap();
        let completed_notice = completed_notice.unwrap();
        assert_eq!(completed_notice.severity, Severity::Success);
        assert_eq!(completed_notice.title, "Tarefa concluída • Trabalho");
        assert!(completed_notice.message.contains("Revisar código"));
        assert!(completed_notice.message.contains("100%"));
    }

    #[test]
    fn creates_encrypted_backup_readable_with_recovery_passphrase_and_updates_health() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("teteloso.sqlite3");
        let backups_dir = dir.path().join("backups");
        let db = EncryptedDatabase::open(&db_path, "source-db-key").unwrap();
        let shared = db.into_shared_connection();

        let now = crate::domain::time::parse_timestamp_utc("2026-12-29T15:00:00Z").unwrap();
        CreateTask::new(SqliteTaskRepository::new(shared.clone()))
            .execute_at(
                CreateTaskInput {
                    title: "Backup critical task".into(),
                    description: Some("Must survive export".into()),
                    category: "Segurança".into(),
                    due_at: None,
                    priority: TaskPriority::High,
                    tags: vec!["Backup".into()],
                },
                now,
            )
            .unwrap();

        let repo = SqliteBackupRepository::new(shared.clone(), backups_dir.clone());
        let short_err = crate::application::use_cases::CreateEncryptedBackup::new(repo.clone())
            .execute_at("too-short", now);
        assert!(matches!(
            short_err,
            Err(ApplicationError::Validation(
                crate::domain::value_objects::DomainError::InvalidBackupPassphrase
            ))
        ));

        let record = crate::application::use_cases::CreateEncryptedBackup::new(repo.clone())
            .execute_at("strong-recovery-passphrase-2026", now)
            .unwrap();
        assert_eq!(record.status, "completed");
        assert!(record
            .file_name
            .starts_with("teteloso-backup-20261229150000-"));

        let backup_path = backups_dir.join(&record.file_name);
        assert!(backup_path.is_file());
        let raw_bytes = std::fs::read(&backup_path).unwrap();
        assert!(!raw_bytes.starts_with(b"SQLite format 3\0"));

        // Wrong passphrase must fail.
        assert!(EncryptedDatabase::open(&backup_path, "wrong-passphrase").is_err());

        // Recovery passphrase opens cleanly and preserves data + integrity.
        let restored =
            EncryptedDatabase::open(&backup_path, "strong-recovery-passphrase-2026").unwrap();
        let integrity: String = restored
            .connection()
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        let kdf_iter: i64 = restored
            .connection()
            .query_row("PRAGMA kdf_iter", [], |row| row.get::<_, String>(0))
            .unwrap()
            .parse()
            .unwrap();
        let count: i64 = restored
            .connection()
            .query_row(
                "SELECT count(*) FROM tasks WHERE title = 'Backup critical task'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(integrity, "ok");
        assert!(
            kdf_iter >= 256_000,
            "expected SQLCipher 4 KDF >= 256000, got {kdf_iter}"
        );
        assert_eq!(count, 1);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir_mode = std::fs::metadata(&backups_dir)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            let file_mode = std::fs::metadata(&backup_path)
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(dir_mode, 0o700);
            assert_eq!(file_mode, 0o600);
        }

        // System health and list_backups reflect the completed backup.
        let health = SqliteSystemHealthProvider::new(shared)
            .get_health()
            .unwrap();
        assert_eq!(health.last_backup.as_deref(), Some("2026-12-29T15:00:00Z"));
        let history = crate::application::use_cases::ListBackups::new(repo)
            .execute()
            .unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].file_name, record.file_name);
    }

    #[test]
    fn enforces_backup_cooldown_and_prunes_oldest_backups_beyond_retention_limit() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("teteloso.sqlite3");
        let backups_dir = dir.path().join("backups");
        let db = EncryptedDatabase::open(&db_path, "source-db-key").unwrap();
        let shared = db.into_shared_connection();

        let repo = SqliteBackupRepository::with_max_retained(shared, backups_dir.clone(), 2);
        let use_case = crate::application::use_cases::CreateEncryptedBackup::new(repo.clone());
        let t0 = crate::domain::time::parse_timestamp_utc("2026-12-31T10:00:00Z").unwrap();

        let first = use_case
            .execute_at("strong-recovery-passphrase-2026", t0)
            .unwrap();

        // Immediate retry within 60s must be rate-limited.
        let t_soon = crate::domain::time::parse_timestamp_utc("2026-12-31T10:00:59Z").unwrap();
        let rate_limited = use_case.execute_at("strong-recovery-passphrase-2026", t_soon);
        assert!(matches!(
            rate_limited,
            Err(ApplicationError::Validation(
                crate::domain::value_objects::DomainError::BackupRateLimited {
                    retry_after_seconds: 1
                }
            ))
        ));

        // After 60s, second and third backups succeed; retention=2 prunes the oldest file + row.
        let t1 = crate::domain::time::parse_timestamp_utc("2026-12-31T10:01:00Z").unwrap();
        let second = use_case
            .execute_at("strong-recovery-passphrase-2026", t1)
            .unwrap();
        let t2 = crate::domain::time::parse_timestamp_utc("2026-12-31T10:02:00Z").unwrap();
        let third = use_case
            .execute_at("strong-recovery-passphrase-2026", t2)
            .unwrap();

        assert!(!backups_dir.join(&first.file_name).exists());
        assert!(backups_dir.join(&second.file_name).is_file());
        assert!(backups_dir.join(&third.file_name).is_file());

        let retained = crate::application::use_cases::ListBackups::new(repo)
            .execute()
            .unwrap();
        assert_eq!(retained.len(), 2);
        assert_eq!(retained[0].file_name, third.file_name);
        assert_eq!(retained[1].file_name, second.file_name);
    }

    #[test]
    fn enforces_backup_cooldown_atomically_under_concurrent_calls() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("teteloso.sqlite3");
        let backups_dir = dir.path().join("backups");
        let db = EncryptedDatabase::open(&db_path, "source-db-key").unwrap();
        let shared = db.into_shared_connection();

        let repo = SqliteBackupRepository::new(shared, backups_dir);
        let now = crate::domain::time::parse_timestamp_utc("2026-12-31T10:00:00Z").unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(4));

        let handles: Vec<_> = (0..4)
            .map(|_| {
                let repo = repo.clone();
                let barrier = barrier.clone();
                std::thread::spawn(move || {
                    barrier.wait();
                    crate::application::use_cases::CreateEncryptedBackup::new(repo)
                        .execute_at("strong-recovery-passphrase-2026", now)
                })
            })
            .collect();

        let mut successes = 0usize;
        let mut rate_limited = 0usize;
        for handle in handles {
            match handle.join().unwrap() {
                Ok(_) => successes += 1,
                Err(ApplicationError::Validation(
                    crate::domain::value_objects::DomainError::BackupRateLimited { .. },
                )) => rate_limited += 1,
                Err(other) => panic!("unexpected backup error: {other}"),
            }
        }
        assert_eq!(successes, 1);
        assert_eq!(rate_limited, 3);
    }

    #[test]
    fn backup_cooldown_is_not_evicted_by_failed_backup_rows() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("teteloso.sqlite3");
        let backups_dir = dir.path().join("backups");
        let db = EncryptedDatabase::open(&db_path, "source-db-key").unwrap();
        let shared = db.into_shared_connection();

        let repo = SqliteBackupRepository::new(shared.clone(), backups_dir);
        let use_case = crate::application::use_cases::CreateEncryptedBackup::new(repo);
        let t0 = crate::domain::time::parse_timestamp_utc("2026-12-31T10:00:00Z").unwrap();
        use_case
            .execute_at("strong-recovery-passphrase-2026", t0)
            .unwrap();

        // Insert 12 newer 'failed' rows so the completed row falls outside LIMIT 10 in list_backups.
        {
            let conn = shared.lock();
            for index in 1..=12 {
                conn.execute(
                    "INSERT INTO backups (id, completed_at, status, location) VALUES (?1, ?2, 'failed', ?3)",
                    rusqlite::params![
                        format!("failed-{index}"),
                        format!("2026-12-31T10:00:{index:02}Z"),
                        format!("failed-{index}.sqlite3"),
                    ],
                )
                .unwrap();
            }
        }

        let t_soon = crate::domain::time::parse_timestamp_utc("2026-12-31T10:00:30Z").unwrap();
        let result = use_case.execute_at("strong-recovery-passphrase-2026", t_soon);
        assert!(matches!(
            result,
            Err(ApplicationError::Validation(
                crate::domain::value_objects::DomainError::BackupRateLimited {
                    retry_after_seconds: 30
                }
            ))
        ));
    }

    #[test]
    fn caches_pragma_quick_check_across_repeated_health_reads() {
        let connection = database();
        let cache = super::HealthCheckCache::default();
        let provider = SqliteSystemHealthProvider::with_cache(connection, cache.clone());

        assert_eq!(provider.get_health().unwrap().database_status, "available");
        assert_eq!(provider.get_health().unwrap().database_status, "available");
        assert_eq!(provider.get_health().unwrap().database_status, "available");
        assert_eq!(cache.quick_check_runs(), 1);
    }
}
