use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::{Duration, Instant},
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

const TEST_NOTIFICATION_COOLDOWN: Duration = Duration::from_secs(5);

pub struct BackupSlotGuard {
    in_progress: Arc<AtomicBool>,
}

impl Drop for BackupSlotGuard {
    fn drop(&mut self) {
        self.in_progress.store(false, Ordering::SeqCst);
    }
}

#[derive(Clone)]
pub struct AppState {
    connection: Arc<Mutex<Connection>>,
    health_cache: HealthCheckCache,
    backups_dir: PathBuf,
    test_now: Option<Timestamp>,
    allow_exit: Arc<AtomicBool>,
    last_test_notification: Arc<Mutex<Option<Instant>>>,
    backup_in_progress: Arc<AtomicBool>,
}

impl AppState {
    pub fn new(connection: Arc<Mutex<Connection>>, backups_dir: PathBuf) -> Self {
        Self {
            connection,
            health_cache: HealthCheckCache::default(),
            backups_dir,
            test_now: None,
            allow_exit: Arc::new(AtomicBool::new(false)),
            last_test_notification: Arc::new(Mutex::new(None)),
            backup_in_progress: Arc::new(AtomicBool::new(false)),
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
            last_test_notification: Arc::new(Mutex::new(None)),
            backup_in_progress: Arc::new(AtomicBool::new(false)),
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

    pub fn try_acquire_test_notification_slot(&self) -> bool {
        let now = Instant::now();
        let mut last = self.last_test_notification.lock();
        if last.is_some_and(|previous| now.duration_since(previous) < TEST_NOTIFICATION_COOLDOWN) {
            return false;
        }
        *last = Some(now);
        true
    }

    pub fn try_acquire_backup_slot(&self) -> Option<BackupSlotGuard> {
        self.backup_in_progress
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| BackupSlotGuard {
                in_progress: self.backup_in_progress.clone(),
            })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::infrastructure::persistence::encrypted_sqlite::EncryptedDatabase;

    use super::AppState;

    #[test]
    fn backup_slot_guard_blocks_overlap_and_releases_on_drop() {
        let db = EncryptedDatabase::open(":memory:", "state-test-key").unwrap();
        let state = AppState::new(db.into_shared_connection(), PathBuf::from("backups"));

        let first = state.try_acquire_backup_slot();
        assert!(first.is_some());
        assert!(state.try_acquire_backup_slot().is_none());

        drop(first);
        assert!(state.try_acquire_backup_slot().is_some());
    }
}
