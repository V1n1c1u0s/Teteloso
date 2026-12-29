use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};

use rusqlite::{Connection, OptionalExtension};
use thiserror::Error;

const INITIAL_SCHEMA: &str = include_str!("migrations/v1_initial_schema.sql");
const REFERENCE_DATA_SCHEMA: &str = include_str!("migrations/v2_reference_data.sql");
const NOTIFICATION_CATEGORY_SCHEMA: &str =
    include_str!("migrations/v3_notification_categories.sql");
const DELIVERED_REMINDERS_SCHEMA: &str = include_str!("migrations/v4_delivered_reminders.sql");
const LATEST_SCHEMA_VERSION: i64 = 4;

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("database encryption key cannot be empty")]
    EmptyKey,
    #[error("database encryption is unavailable in this SQLite build")]
    EncryptionUnavailable,
    #[error("database cannot be opened with the stored key; the key may be missing or incorrect, or the database may be damaged. The existing file was left unchanged")]
    KeyMismatchOrCorrupt,
    #[error("database directory operation failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("database operation failed: {0}")]
    Sqlite(#[from] rusqlite::Error),
}

pub struct EncryptedDatabase {
    connection: Connection,
}

impl EncryptedDatabase {
    pub fn open(path: impl AsRef<Path>, key: &str) -> Result<Self, DatabaseError> {
        if key.trim().is_empty() {
            return Err(DatabaseError::EmptyKey);
        }

        let path = path.as_ref();
        let is_in_memory = path == Path::new(":memory:");
        let mut created_dirs = Vec::new();
        if !is_in_memory {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                collect_missing_ancestors(parent, &mut created_dirs);
                fs::create_dir_all(parent)?;
                restrict_directory_permissions(&created_dirs)?;
            }
        }

        let connection = Connection::open(path)?;
        connection.pragma_update(None, "key", key)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        Self::verify_encryption(&connection)?;
        Self::migrate(&connection)?;
        if !is_in_memory {
            restrict_database_file_permissions(path)?;
        }
        Ok(Self { connection })
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }

    pub fn into_shared_connection(self) -> Arc<Mutex<Connection>> {
        Arc::new(Mutex::new(self.connection))
    }

    fn verify_encryption(connection: &Connection) -> Result<(), DatabaseError> {
        let cipher_version: Option<String> = connection
            .query_row("PRAGMA cipher_version", [], |row| row.get(0))
            .optional()?;
        if cipher_version.is_none() {
            return Err(DatabaseError::EncryptionUnavailable);
        }

        connection
            .query_row("SELECT count(*) FROM sqlite_master", [], |row| {
                row.get::<_, i64>(0)
            })
            .map_err(|_| DatabaseError::KeyMismatchOrCorrupt)?;
        Ok(())
    }

    fn migrate(connection: &Connection) -> Result<(), DatabaseError> {
        let mut version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        while version < LATEST_SCHEMA_VERSION {
            let next_version = version + 1;
            let migration = match next_version {
                1 => INITIAL_SCHEMA,
                2 => REFERENCE_DATA_SCHEMA,
                3 => NOTIFICATION_CATEGORY_SCHEMA,
                4 => DELIVERED_REMINDERS_SCHEMA,
                _ => break,
            };
            let transaction = connection.unchecked_transaction()?;
            transaction.execute_batch(migration)?;
            transaction.pragma_update(None, "user_version", next_version)?;
            transaction.commit()?;
            version = next_version;
        }
        Ok(())
    }
}

#[cfg(unix)]
fn collect_missing_ancestors(dir: &Path, created_dirs: &mut Vec<std::path::PathBuf>) {
    let mut cursor = Some(dir);
    while let Some(candidate) = cursor {
        if candidate.as_os_str().is_empty() || candidate.exists() {
            break;
        }
        created_dirs.push(candidate.to_path_buf());
        cursor = candidate.parent();
    }
}

#[cfg(not(unix))]
fn collect_missing_ancestors(_dir: &Path, _created_dirs: &mut Vec<std::path::PathBuf>) {}

#[cfg(unix)]
fn restrict_directory_permissions(dirs: &[std::path::PathBuf]) -> Result<(), std::io::Error> {
    use std::os::unix::fs::PermissionsExt;

    for dir in dirs {
        if dir.is_dir() {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn restrict_directory_permissions(_dirs: &[std::path::PathBuf]) -> Result<(), std::io::Error> {
    Ok(())
}

#[cfg(unix)]
fn restrict_database_file_permissions(path: &Path) -> Result<(), std::io::Error> {
    use std::os::unix::fs::PermissionsExt;

    let file_mode = fs::Permissions::from_mode(0o600);
    if path.is_file() {
        fs::set_permissions(path, file_mode.clone())?;
    }
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let sidecar_path = Path::new(&sidecar);
        if sidecar_path.is_file() {
            fs::set_permissions(sidecar_path, file_mode.clone())?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn restrict_database_file_permissions(_path: &Path) -> Result<(), std::io::Error> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::{DatabaseError, EncryptedDatabase};

    #[test]
    fn rejects_empty_encryption_key_before_opening_database() {
        let result = EncryptedDatabase::open(":memory:", " ");
        assert!(matches!(result, Err(DatabaseError::EmptyKey)));
    }

    #[test]
    fn migration_defines_initial_schema() {
        assert!(super::INITIAL_SCHEMA.contains("CREATE TABLE IF NOT EXISTS tasks"));
        assert!(super::INITIAL_SCHEMA.contains("CREATE TABLE IF NOT EXISTS notifications"));
        assert!(super::REFERENCE_DATA_SCHEMA.contains("CREATE TABLE calendar_events"));
        assert!(super::REFERENCE_DATA_SCHEMA.contains("CREATE TABLE task_history"));
        assert!(super::NOTIFICATION_CATEGORY_SCHEMA
            .contains("ALTER TABLE notifications ADD COLUMN category"));
    }

    #[test]
    fn encrypted_database_applies_all_migrations() {
        let database = EncryptedDatabase::open(":memory:", "test-only-key").unwrap();
        let version: i64 = database
            .connection()
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        let table_exists: i64 = database
            .connection()
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'tasks'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(version, 4);
        assert_eq!(table_exists, 1);
    }

    #[test]
    fn migrations_v2_and_v3_add_reference_fields_without_replacing_v1() {
        let database = EncryptedDatabase::open(":memory:", "test-only-key").unwrap();
        let connection = database.connection();
        let priority_column: i64 = connection
            .query_row(
                "SELECT count(*) FROM pragma_table_info('tasks') WHERE name = 'priority'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let events_table: i64 = connection.query_row(
            "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'calendar_events'",
            [],
            |row| row.get(0),
        ).unwrap();
        let tags_table: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'task_tags'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let history_table: i64 = connection
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 'task_history'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let notification_category: i64 = connection
            .query_row(
                "SELECT count(*) FROM pragma_table_info('notifications') WHERE name = 'category'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(
            (priority_column, events_table, tags_table, history_table),
            (1, 1, 1, 1)
        );
        assert_eq!(notification_category, 1);
    }

    #[test]
    fn upgrades_existing_v1_database_without_losing_user_tasks() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("existing-v1.sqlite3");
        {
            let connection = Connection::open(&path).unwrap();
            connection
                .pragma_update(None, "key", "v1-upgrade-test-only-key")
                .unwrap();
            connection.execute_batch(super::INITIAL_SCHEMA).unwrap();
            connection.pragma_update(None, "user_version", 1).unwrap();
            connection.execute("INSERT INTO tasks (id, title, category, progress, status, due_at) VALUES ('preserved-task', 'Preserve this task', 'Trabalho', 40, 'in_progress', NULL)", []).unwrap();
            connection.execute("INSERT INTO notifications (id, title, message, severity, is_read) VALUES ('preserved-notice', 'Alerta antigo', 'Mensagem preservada', 'info', 0)", []).unwrap();
        }

        let database = EncryptedDatabase::open(&path, "v1-upgrade-test-only-key").unwrap();
        let connection = database.connection();
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        let task: (String, i64, String) = connection
            .query_row(
                "SELECT title, progress, priority FROM tasks WHERE id = 'preserved-task'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        let notice_category: String = connection
            .query_row(
                "SELECT category FROM notifications WHERE id = 'preserved-notice'",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(version, 4);
        assert_eq!(task, ("Preserve this task".into(), 40, "medium".into()));
        assert_eq!(notice_category, "Sistema");
    }

    #[test]
    fn encrypted_database_rejects_an_invalid_key() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("test.db");
        drop(EncryptedDatabase::open(&path, "correct-test-key").unwrap());

        let result = EncryptedDatabase::open(&path, "incorrect-test-key");

        assert!(matches!(result, Err(DatabaseError::KeyMismatchOrCorrupt)));
    }

    #[test]
    fn rejects_a_plaintext_sqlite_file_without_overwriting_it() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("plaintext.db");
        let plaintext = Connection::open(&path).unwrap();
        plaintext.execute_batch("CREATE TABLE existing_data (value TEXT); INSERT INTO existing_data VALUES ('preserve me');").unwrap();
        drop(plaintext);

        let result = EncryptedDatabase::open(&path, "test-key");
        let verification = Connection::open(&path).unwrap();
        let value: String = verification
            .query_row("SELECT value FROM existing_data", [], |row| row.get(0))
            .unwrap();

        assert!(matches!(result, Err(DatabaseError::KeyMismatchOrCorrupt)));
        assert_eq!(value, "preserve me");
    }

    #[cfg(unix)]
    #[test]
    fn sets_restrictive_unix_permissions_on_app_created_dir_and_database_files() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let nested_dir = directory.path().join("app-owned-dir");
        let path = nested_dir.join("teteloso.sqlite3");
        let wal_path = nested_dir.join("teteloso.sqlite3-wal");

        let first = EncryptedDatabase::open(&path, "permissions-test-key").unwrap();
        first
            .connection()
            .pragma_update(None, "journal_mode", "WAL")
            .unwrap();
        first
            .connection()
            .execute(
                "INSERT INTO tasks (id, title, category, progress, status) VALUES ('perm-test', 'Perm check', 'Security', 0, 'not_started')",
                [],
            )
            .unwrap();
        assert!(wal_path.is_file(), "WAL sidecar should exist while open");
        std::fs::set_permissions(&wal_path, std::fs::Permissions::from_mode(0o644)).unwrap();

        let _second = EncryptedDatabase::open(&path, "permissions-test-key").unwrap();

        let dir_mode = std::fs::metadata(&nested_dir).unwrap().permissions().mode() & 0o777;
        let file_mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        let wal_mode = std::fs::metadata(&wal_path).unwrap().permissions().mode() & 0o777;

        assert_eq!(dir_mode, 0o700);
        assert_eq!(file_mode, 0o600);
        assert_eq!(wal_mode, 0o600);
    }
}
