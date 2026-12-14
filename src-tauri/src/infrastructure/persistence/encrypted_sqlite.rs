use std::{
    fs,
    path::Path,
    sync::{Arc, Mutex},
};

use rusqlite::{Connection, OptionalExtension};
use thiserror::Error;

const INITIAL_SCHEMA: &str = include_str!("migrations/v1_initial_schema.sql");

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
        Self::verify_encryption(&connection)?;
        Self::migrate(&connection)?;
        Ok(Self { connection })
    }

    pub fn connection(&self) -> &Connection {
        &self.connection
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
        let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version < 1 {
            let transaction = connection.unchecked_transaction()?;
            transaction.execute_batch(INITIAL_SCHEMA)?;
            transaction.pragma_update(None, "user_version", 1)?;
            transaction.commit()?;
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
    }

    #[test]
    fn encrypted_database_applies_migration_v1() {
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

        assert_eq!(version, 1);
        assert_eq!(table_exists, 1);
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
