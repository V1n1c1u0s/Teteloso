use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use jiff::Timestamp;
use parking_lot::Mutex;
use rusqlite::Connection;

use crate::{
    application::ports::SystemHealthProvider,
    domain::time::now_utc,
    infrastructure::persistence::repositories::{
        HealthCheckCache, SqliteBackupRepository, SqliteCalendarEventRepository,
        SqliteNotificationRepository, SqlitePreferenceRepository, SqliteSystemHealthProvider,
        SqliteTaskRepository,
    },
};

#[derive(Clone)]
pub struct AppState {
    connection: Arc<Mutex<Connection>>,
    health_cache: HealthCheckCache,
    backups_dir: PathBuf,
    test_now: Option<Timestamp>,
    allow_exit: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(connection: Arc<Mutex<Connection>>, backups_dir: PathBuf) -> Self {
        Self {
            connection,
            health_cache: HealthCheckCache::default(),
            backups_dir,
            test_now: None,
            allow_exit: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn with_test_clock(
        connection: Arc<Mutex<Connection>>,
        backups_dir: PathBuf,
        test_now: Timestamp,
    ) -> Self {
        Self {
            connection,
            health_cache: HealthCheckCache::default(),
            backups_dir,
            test_now: Some(test_now),
            allow_exit: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn now(&self) -> Timestamp {
        self.test_now.unwrap_or_else(now_utc)
    }

    pub fn task_repository(&self) -> SqliteTaskRepository {
        SqliteTaskRepository::new(self.connection.clone())
    }

    pub fn calendar_event_repository(&self) -> SqliteCalendarEventRepository {
        SqliteCalendarEventRepository::new(self.connection.clone())
    }

    pub fn notification_repository(&self) -> SqliteNotificationRepository {
        SqliteNotificationRepository::new(self.connection.clone())
    }

    pub fn preference_repository(&self) -> SqlitePreferenceRepository {
        SqlitePreferenceRepository::new(self.connection.clone())
    }

    pub fn system_health_provider(&self) -> SqliteSystemHealthProvider {
        SqliteSystemHealthProvider::with_cache(self.connection.clone(), self.health_cache.clone())
    }

    pub fn backup_repository(&self) -> SqliteBackupRepository {
        SqliteBackupRepository::new(self.connection.clone(), self.backups_dir.clone())
    }

    pub fn prime_health_cache(&self) {
        let _ = self.system_health_provider().get_health();
    }

    pub fn request_exit(&self) {
        self.allow_exit.store(true, Ordering::SeqCst);
    }

    pub fn is_exit_requested(&self) -> bool {
        self.allow_exit.load(Ordering::SeqCst)
    }
}
