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

        if let Some(parent) = path
            .as_ref()
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            fs::create_dir_all(parent)?;
        }

        let connection = Connection::open(path)?;
        connection.pragma_update(None, "key", key)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        Self::verify_encryption(&connection)?;
        Self::migrate(&connection)?;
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
}
