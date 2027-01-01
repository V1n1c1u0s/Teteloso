use std::{
    fs::{self, OpenOptions},
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Arc,
};

use parking_lot::Mutex;
use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;
use zeroize::Zeroizing;

use crate::domain::time::{format_utc_rfc3339, parse_timestamp_utc};

const SQLITE_SIDECAR_SUFFIXES: [&str; 3] = ["-journal", "-wal", "-shm"];

const INITIAL_SCHEMA: &str = include_str!("migrations/v1_initial_schema.sql");
const REFERENCE_DATA_SCHEMA: &str = include_str!("migrations/v2_reference_data.sql");
const NOTIFICATION_CATEGORY_SCHEMA: &str =
    include_str!("migrations/v3_notification_categories.sql");
const DELIVERED_REMINDERS_SCHEMA: &str = include_str!("migrations/v4_delivered_reminders.sql");
const TASK_CONSTRAINTS_SCHEMA: &str = include_str!("migrations/v5_task_constraints.sql");
pub(crate) const LATEST_SCHEMA_VERSION: i64 = 6;

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("database encryption key cannot be empty")]
    EmptyKey,
    #[error("database encryption key could not be applied")]
    KeySetupFailed,
    #[error("database encryption is unavailable in this SQLite build")]
    EncryptionUnavailable,
    #[error("database cannot be opened with the stored key; the key may be missing or incorrect, or the database may be damaged. The existing file was left unchanged")]
    KeyMismatchOrCorrupt,
    #[error("O banco de dados local usa a versão de esquema v{found}, mais recente que a suportada (v{supported}). Atualize o teteloso para abrir seus dados com segurança.")]
    UnsupportedSchemaVersion { found: i64, supported: i64 },
    #[error("database migration failed foreign-key integrity verification")]
    ForeignKeyIntegrityFailed,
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
        let mut created_file = false;
        if !is_in_memory {
            if let Some(parent) = path
                .parent()
                .filter(|parent| !parent.as_os_str().is_empty())
            {
                ensure_non_symlink_parent_dir(parent)?;
            }
            created_file = prepare_database_file(path)?;
        }

        let open_result = (|| -> Result<Self, DatabaseError> {
            let connection = Connection::open(path)?;
            apply_sqlcipher_key(&connection, key)?;
            connection.pragma_update(None, "foreign_keys", "ON")?;
            Self::verify_encryption(&connection)?;
            Self::migrate(&connection, (!is_in_memory).then_some(path), key)?;
            if !is_in_memory {
                restrict_database_file_permissions(path)?;
            }
            Ok(Self { connection })
        })();

        if open_result.is_err() && created_file {
            let _ = fs::remove_file(path);
        }
        open_result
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

    fn migrate(
        connection: &Connection,
        on_disk_path: Option<&Path>,
        key: &str,
    ) -> Result<(), DatabaseError> {
        let mut version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version > LATEST_SCHEMA_VERSION {
            return Err(DatabaseError::UnsupportedSchemaVersion {
                found: version,
                supported: LATEST_SCHEMA_VERSION,
            });
        }

        if version == LATEST_SCHEMA_VERSION {
            if let Some(db_path) = on_disk_path {
                cleanup_stale_pre_migration_snapshots(connection, db_path);
            }
            return Ok(());
        }

        if let Some(db_path) =
            on_disk_path.filter(|_| version > 0 && version < LATEST_SCHEMA_VERSION)
        {
            let snapshot_path = pre_migration_snapshot_path(db_path, LATEST_SCHEMA_VERSION);
            export_encrypted_sqlite_snapshot(connection, &snapshot_path, key, version)?;
        }

        while version < LATEST_SCHEMA_VERSION {
            let next_version = version + 1;
            if next_version == 6 {
                let transaction = connection.unchecked_transaction()?;
                migrate_v6_utc_timestamps_and_base_statuses(&transaction)?;
                transaction.pragma_update(None, "user_version", next_version)?;
                transaction.commit()?;
                version = next_version;
                continue;
            }

            let migration = match next_version {
                1 => INITIAL_SCHEMA,
                2 => REFERENCE_DATA_SCHEMA,
                3 => NOTIFICATION_CATEGORY_SCHEMA,
                4 => DELIVERED_REMINDERS_SCHEMA,
                5 => TASK_CONSTRAINTS_SCHEMA,
                _ => break,
            };

            let rebuilds_referenced_table = next_version == 5;
            if rebuilds_referenced_table {
                connection.pragma_update(None, "foreign_keys", "OFF")?;
            }

            let step_result = (|| -> Result<(), DatabaseError> {
                let transaction = connection.unchecked_transaction()?;
                transaction.execute_batch(migration)?;
                if rebuilds_referenced_table {
                    let fk_violation: Option<String> = transaction
                        .query_row("PRAGMA foreign_key_check", [], |row| row.get(0))
                        .optional()?;
                    if fk_violation.is_some() {
                        return Err(DatabaseError::ForeignKeyIntegrityFailed);
                    }
                }
                transaction.pragma_update(None, "user_version", next_version)?;
                transaction.commit()?;
                Ok(())
            })();

            if rebuilds_referenced_table {
                let _ = connection.pragma_update(None, "foreign_keys", "ON");
            }
            step_result?;
            version = next_version;
        }
        Ok(())
    }
}

/// Migration v6: normalizes legacy naive local timestamps across all tables into UTC RFC 3339
/// (`YYYY-MM-DDTHH:MM:SSZ`) and rewrites stale persisted `'overdue'` task statuses to their
/// non-derived base status (`'not_started'` or `'in_progress'`) since `overdue` is derived on read.
fn migrate_v6_utc_timestamps_and_base_statuses(
    transaction: &rusqlite::Transaction<'_>,
) -> Result<(), DatabaseError> {
    fn normalize_column(
        tx: &rusqlite::Transaction<'_>,
        table: &str,
        id_col: &str,
        ts_col: &str,
    ) -> Result<(), rusqlite::Error> {
        let select_sql =
            format!("SELECT {id_col}, {ts_col} FROM {table} WHERE {ts_col} IS NOT NULL");
        let update_sql = format!("UPDATE {table} SET {ts_col} = ?1 WHERE {id_col} = ?2");
        let mut updates = Vec::new();
        {
            let mut stmt = tx.prepare(&select_sql)?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            for row in rows {
                let (id, raw) = row?;
                if raw.ends_with('Z') && raw.contains('T') {
                    continue;
                }
                if let Some(parsed) = parse_timestamp_utc(&raw) {
                    let utc = format_utc_rfc3339(parsed);
                    if utc != raw {
                        updates.push((utc, id));
                    }
                }
            }
        }
        for (utc, id) in updates {
            tx.execute(&update_sql, params![utc, id])?;
        }
        Ok(())
    }

    normalize_column(transaction, "tasks", "id", "due_at")?;
    normalize_column(transaction, "tasks", "id", "created_at")?;
    normalize_column(transaction, "tasks", "id", "updated_at")?;

    // Update `starts_at` and `ends_at` in a single statement so negative/positive UTC offsets
    // never transiently violate `CHECK (datetime(ends_at) > datetime(starts_at))`.
    let mut event_updates = Vec::new();
    {
        let mut stmt = transaction.prepare("SELECT id, starts_at, ends_at FROM calendar_events")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        for row in rows {
            let (id, raw_start, raw_end) = row?;
            let new_start = if raw_start.ends_with('Z') && raw_start.contains('T') {
                raw_start.clone()
            } else {
                parse_timestamp_utc(&raw_start)
                    .map(format_utc_rfc3339)
                    .unwrap_or_else(|| raw_start.clone())
            };
            let new_end = if raw_end.ends_with('Z') && raw_end.contains('T') {
                raw_end.clone()
            } else {
                parse_timestamp_utc(&raw_end)
                    .map(format_utc_rfc3339)
                    .unwrap_or_else(|| raw_end.clone())
            };
            if new_start != raw_start || new_end != raw_end {
                event_updates.push((new_start, new_end, id));
            }
        }
    }
    for (new_start, new_end, id) in event_updates {
        transaction.execute(
            "UPDATE calendar_events SET starts_at = ?1, ends_at = ?2 WHERE id = ?3",
            params![new_start, new_end, id],
        )?;
    }

    normalize_column(transaction, "calendar_events", "id", "created_at")?;
    normalize_column(transaction, "calendar_events", "id", "updated_at")?;
    normalize_column(transaction, "notifications", "id", "created_at")?;
    normalize_column(transaction, "task_history", "id", "recorded_at")?;
    normalize_column(transaction, "backups", "id", "completed_at")?;
    normalize_column(
        transaction,
        "delivered_reminders",
        "dedup_key",
        "delivered_at",
    )?;

    transaction.execute(
        "UPDATE tasks SET status = CASE WHEN progress = 0 THEN 'not_started' ELSE 'in_progress' END WHERE status = 'overdue'",
        [],
    )?;
    Ok(())
}

pub(crate) fn pre_migration_snapshot_path(db_path: &Path, target_version: i64) -> PathBuf {
    let stem = db_path
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("teteloso");
    let file_name = format!("{stem}.pre-v{target_version}.sqlite3.bak");
    db_path
        .parent()
        .map(|parent| parent.join(&file_name))
        .unwrap_or_else(|| PathBuf::from(file_name))
}

/// Removes stale `<stem>.pre-v<N>.sqlite3.bak` pre-migration snapshots on a subsequent healthy
/// open after confirming `PRAGMA quick_check == "ok"`. Never follows symlinks and never deletes
/// the snapshot created during an in-progress upgrade open.
fn cleanup_stale_pre_migration_snapshots(connection: &Connection, db_path: &Path) {
    let integrity_ok = connection
        .query_row("PRAGMA quick_check", [], |row| row.get::<_, String>(0))
        .is_ok_and(|result| result == "ok");
    if !integrity_ok {
        return;
    }

    let Some(parent) = db_path.parent().filter(|p| !p.as_os_str().is_empty()) else {
        return;
    };
    let stem = db_path
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("teteloso");
    let prefix = format!("{stem}.pre-v");
    let suffix = ".sqlite3.bak";

    let Ok(entries) = fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        let Some(version_part) = name
            .strip_prefix(&prefix)
            .and_then(|rest| rest.strip_suffix(suffix))
        else {
            continue;
        };
        let Ok(target_version) = version_part.parse::<i64>() else {
            continue;
        };
        if target_version <= 0 || target_version > LATEST_SCHEMA_VERSION {
            continue;
        }
        let path = entry.path();
        if fs::symlink_metadata(&path)
            .is_ok_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
        {
            let _ = fs::remove_file(&path);
            for sidecar_suffix in ["-journal", "-wal", "-shm"] {
                let mut sidecar = path.as_os_str().to_os_string();
                sidecar.push(sidecar_suffix);
                let sidecar_path = Path::new(&sidecar);
                if fs::symlink_metadata(sidecar_path)
                    .is_ok_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
                {
                    let _ = fs::remove_file(sidecar_path);
                }
            }
        }
    }
}

/// Exports the currently open encrypted SQLCipher database into a new encrypted SQLCipher file
/// at `destination` using `passphrase`, preserving `user_version` and enforcing `0o600` on Unix.
/// Never writes an unencrypted copy to disk.
pub(crate) fn export_encrypted_sqlite_snapshot(
    connection: &Connection,
    destination: &Path,
    passphrase: &str,
    user_version: i64,
) -> Result<(), DatabaseError> {
    if passphrase.trim().is_empty() {
        return Err(DatabaseError::EmptyKey);
    }

    if let Some(parent) = destination
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        ensure_non_symlink_parent_dir(parent)?;
    }

    match fs::symlink_metadata(destination) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(std::io::Error::other("backup destination cannot be a symlink").into());
        }
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }

    let temp_path = {
        let mut os = destination.as_os_str().to_os_string();
        os.push(".tmp");
        PathBuf::from(os)
    };
    match fs::symlink_metadata(&temp_path) {
        Ok(meta) if meta.file_type().is_symlink() => {
            return Err(std::io::Error::other("temporary backup path cannot be a symlink").into());
        }
        Ok(_) => {
            fs::remove_file(&temp_path)?;
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    create_private_empty_file(&temp_path)?;

    let temp_str = match temp_path.to_str() {
        Some(value) => value,
        None => {
            let _ = fs::remove_file(&temp_path);
            return Err(std::io::Error::new(
                ErrorKind::InvalidInput,
                "backup destination path is not valid UTF-8",
            )
            .into());
        }
    };

    if let Err(error) = connection.execute(
        "ATTACH DATABASE ?1 AS teteloso_export KEY ?2",
        params![temp_str, passphrase],
    ) {
        let _ = fs::remove_file(&temp_path);
        return Err(DatabaseError::Sqlite(error));
    }

    let export_result = (|| -> Result<(), rusqlite::Error> {
        connection.query_row("SELECT sqlcipher_export('teteloso_export')", [], |_| Ok(()))?;
        connection.pragma_update(Some("teteloso_export"), "user_version", user_version)?;
        Ok(())
    })();

    let detach_result = connection.execute_batch("DETACH DATABASE teteloso_export");
    if let Err(error) = export_result {
        let _ = fs::remove_file(&temp_path);
        return Err(DatabaseError::Sqlite(error));
    }
    if let Err(error) = detach_result {
        let _ = fs::remove_file(&temp_path);
        return Err(DatabaseError::Sqlite(error));
    }

    if let Err(error) = restrict_database_file_permissions(&temp_path) {
        let _ = fs::remove_file(&temp_path);
        return Err(DatabaseError::Io(error));
    }
    if let Err(error) = fs::rename(&temp_path, destination) {
        let _ = fs::remove_file(&temp_path);
        return Err(DatabaseError::Io(error));
    }
    restrict_database_file_permissions(destination)?;
    Ok(())
}

/// Ensures an app-owned directory exists, is not a symlink, and has `0o700` permissions on Unix.
pub(crate) fn ensure_private_directory(dir: &Path) -> Result<(), std::io::Error> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(std::io::Error::other(
                    "private directory cannot be a symlink",
                ));
            }
            if !meta.is_dir() {
                return Err(std::io::Error::other(
                    "expected a directory for private storage",
                ));
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            create_private_dir_all(dir)?;
        }
        Err(error) => return Err(error),
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn create_private_dir_all(dir: &Path) -> Result<(), std::io::Error> {
    let mut created_dirs = Vec::new();
    collect_missing_ancestors(dir, &mut created_dirs);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    #[cfg(not(unix))]
    {
        fs::create_dir_all(dir)?;
    }
    restrict_directory_permissions(&created_dirs)?;
    Ok(())
}

fn apply_sqlcipher_key(connection: &Connection, key: &str) -> Result<(), DatabaseError> {
    if key.contains('\0') {
        return Err(DatabaseError::KeySetupFailed);
    }

    let escaped_len = key.len() + key.bytes().filter(|&byte| byte == b'\'').count();
    let mut pragma = Zeroizing::new(String::with_capacity(
        "PRAGMA key = '';".len() + escaped_len,
    ));
    pragma.push_str("PRAGMA key = '");
    for ch in key.chars() {
        if ch == '\'' {
            pragma.push_str("''");
        } else {
            pragma.push(ch);
        }
    }
    pragma.push_str("';");

    connection
        .execute_batch(pragma.as_str())
        .map_err(|_| DatabaseError::KeySetupFailed)
}

fn ensure_non_symlink_parent_dir(parent: &Path) -> Result<(), std::io::Error> {
    match fs::symlink_metadata(parent) {
        Ok(meta) if meta.file_type().is_symlink() => Err(std::io::Error::other(
            "database parent directory cannot be a symlink",
        )),
        Ok(meta) if !meta.is_dir() => Err(std::io::Error::other(
            "database parent path is not a directory",
        )),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => create_private_dir_all(parent),
        Err(error) => Err(error),
    }
}

fn sidecar_path_for(path: &Path, suffix: &str) -> PathBuf {
    let mut sidecar = path.as_os_str().to_os_string();
    sidecar.push(suffix);
    PathBuf::from(sidecar)
}

fn prepare_database_file(path: &Path) -> Result<bool, std::io::Error> {
    for suffix in SQLITE_SIDECAR_SUFFIXES {
        let sidecar = sidecar_path_for(path, suffix);
        match fs::symlink_metadata(&sidecar) {
            Ok(meta) if meta.file_type().is_symlink() => {
                return Err(std::io::Error::other(
                    "database sidecar path cannot be a symlink",
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }

    match fs::symlink_metadata(path) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(std::io::Error::other("database path cannot be a symlink"));
            }
            Ok(false)
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            create_private_empty_file(path)?;
            Ok(true)
        }
        Err(error) => Err(error),
    }
}

fn create_private_empty_file(path: &Path) -> Result<(), std::io::Error> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)?;
    Ok(())
}

#[cfg(unix)]
pub(crate) fn collect_missing_ancestors(dir: &Path, created_dirs: &mut Vec<PathBuf>) {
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
pub(crate) fn collect_missing_ancestors(_dir: &Path, _created_dirs: &mut Vec<PathBuf>) {}

#[cfg(unix)]
pub(crate) fn restrict_directory_permissions(dirs: &[PathBuf]) -> Result<(), std::io::Error> {
    use std::os::unix::fs::PermissionsExt;

    for dir in dirs {
        if dir.is_dir() {
            fs::set_permissions(dir, fs::Permissions::from_mode(0o700))?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn restrict_directory_permissions(_dirs: &[PathBuf]) -> Result<(), std::io::Error> {
    Ok(())
}

#[cfg(unix)]
fn is_regular_non_symlink_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| !meta.file_type().is_symlink() && meta.is_file())
}

#[cfg(unix)]
pub(crate) fn restrict_database_file_permissions(path: &Path) -> Result<(), std::io::Error> {
    use std::os::unix::fs::PermissionsExt;

    let file_mode = fs::Permissions::from_mode(0o600);
    if is_regular_non_symlink_file(path) {
        fs::set_permissions(path, file_mode.clone())?;
    }
    for suffix in SQLITE_SIDECAR_SUFFIXES {
        let sidecar_path = sidecar_path_for(path, suffix);
        if is_regular_non_symlink_file(&sidecar_path) {
            fs::set_permissions(&sidecar_path, file_mode.clone())?;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn restrict_database_file_permissions(_path: &Path) -> Result<(), std::io::Error> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use rusqlite::Connection;

    use super::{
        pre_migration_snapshot_path, DatabaseError, EncryptedDatabase, LATEST_SCHEMA_VERSION,
    };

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
        assert!(super::TASK_CONSTRAINTS_SCHEMA.contains("length(trim(title)) BETWEEN 1 AND 120"));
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

        assert_eq!(version, LATEST_SCHEMA_VERSION);
        assert_eq!(table_exists, 1);
    }

    #[test]
    fn fails_closed_on_newer_schema_version_without_modifying_file() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("future.sqlite3");
        {
            let db = EncryptedDatabase::open(&path, "future-version-key").unwrap();
            db.connection()
                .pragma_update(None, "user_version", LATEST_SCHEMA_VERSION + 1)
                .unwrap();
        }
        let bytes_before = std::fs::read(&path).unwrap();

        let result = EncryptedDatabase::open(&path, "future-version-key");
        let bytes_after = std::fs::read(&path).unwrap();

        assert!(matches!(
            result,
            Err(DatabaseError::UnsupportedSchemaVersion {
                found,
                supported
            }) if found == LATEST_SCHEMA_VERSION + 1 && supported == LATEST_SCHEMA_VERSION
        ));
        assert_eq!(bytes_before, bytes_after);
    }

    #[test]
    fn upgrades_v1_through_v4_databases_to_v5_preserving_data_and_creating_encrypted_snapshot() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("existing-v4.sqlite3");
        {
            let connection = Connection::open(&path).unwrap();
            connection
                .pragma_update(None, "key", "upgrade-test-only-key")
                .unwrap();
            connection
                .pragma_update(None, "foreign_keys", "ON")
                .unwrap();
            connection.execute_batch(super::INITIAL_SCHEMA).unwrap();
            connection
                .execute_batch(super::REFERENCE_DATA_SCHEMA)
                .unwrap();
            connection
                .execute_batch(super::NOTIFICATION_CATEGORY_SCHEMA)
                .unwrap();
            connection
                .execute_batch(super::DELIVERED_REMINDERS_SCHEMA)
                .unwrap();
            connection.pragma_update(None, "user_version", 4).unwrap();
            connection.execute(
                "INSERT INTO tasks (id, title, description, category, progress, status, due_at, priority) VALUES ('preserved-task', 'Preserve this task', 'Detalhe preservado', 'Trabalho', 40, 'in_progress', '2026-12-30T14:00:00', 'high')",
                [],
            ).unwrap();
            connection
                .execute(
                    "INSERT INTO task_tags (task_id, tag) VALUES ('preserved-task', 'Importante')",
                    [],
                )
                .unwrap();
            connection.execute(
                "INSERT INTO task_history (id, task_id, progress, status, recorded_at) VALUES ('hist-1', 'preserved-task', 40, 'in_progress', '2026-12-29T10:00:00')",
                [],
            ).unwrap();
            connection.execute(
                "INSERT INTO calendar_events (id, title, category, starts_at, ends_at) VALUES ('evt-1', 'Reunião', 'Trabalho', '2026-12-30T09:00:00', '2026-12-30T10:00:00')",
                [],
            ).unwrap();
            connection.execute(
                "INSERT INTO notifications (id, title, message, severity, is_read, category) VALUES ('preserved-notice', 'Alerta antigo', 'Mensagem preservada', 'info', 0, 'Sistema')",
                [],
            ).unwrap();
            connection.execute(
                "INSERT INTO delivered_reminders (dedup_key, delivered_at) VALUES ('rem-1', '2026-12-29T10:00:00')",
                [],
            ).unwrap();
            connection
                .execute(
                    "INSERT INTO app_preferences (key, value) VALUES ('reminders_enabled', 'true')",
                    [],
                )
                .unwrap();
            connection.execute(
                "INSERT INTO backups (id, completed_at, status, location) VALUES ('bk-1', '2026-12-29T09:00:00', 'completed', 'old.sqlite3')",
                [],
            ).unwrap();
        }

        let database = EncryptedDatabase::open(&path, "upgrade-test-only-key").unwrap();
        let connection = database.connection();
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        let integrity: String = connection
            .query_row("PRAGMA integrity_check", [], |row| row.get(0))
            .unwrap();
        let fk_issues: i64 = connection
            .prepare("PRAGMA foreign_key_check")
            .unwrap()
            .query_map([], |_| Ok(1_i64))
            .unwrap()
            .count() as i64;
        let counts: (i64, i64, i64, i64, i64, i64, i64, i64) = connection
            .query_row(
                "SELECT
                    (SELECT count(*) FROM tasks),
                    (SELECT count(*) FROM task_tags),
                    (SELECT count(*) FROM task_history),
                    (SELECT count(*) FROM calendar_events),
                    (SELECT count(*) FROM notifications),
                    (SELECT count(*) FROM delivered_reminders),
                    (SELECT count(*) FROM app_preferences),
                    (SELECT count(*) FROM backups)",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                },
            )
            .unwrap();

        assert_eq!(version, 6);
        assert_eq!(integrity, "ok");
        assert_eq!(fk_issues, 0);
        assert_eq!(counts, (1, 1, 1, 1, 1, 1, 1, 1));

        // Legacy naive local timestamps were normalized to UTC RFC 3339 in migration v6.
        let migrated_due: String = connection
            .query_row(
                "SELECT due_at FROM tasks WHERE id = 'preserved-task'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert!(
            migrated_due.ends_with('Z') && migrated_due.contains('T'),
            "expected UTC RFC 3339 due_at, got {migrated_due}"
        );

        // Verify the pre-migration snapshot exists, is encrypted (not plaintext), and readable with the key.
        let snapshot = pre_migration_snapshot_path(&path, 6);
        assert!(snapshot.is_file());
        let raw_header = std::fs::read(&snapshot).unwrap();
        assert!(!raw_header.starts_with(b"SQLite format 3\0"));

        let snap_conn = Connection::open(&snapshot).unwrap();
        snap_conn
            .pragma_update(None, "key", "upgrade-test-only-key")
            .unwrap();
        let snap_version: i64 = snap_conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        let snap_title: String = snap_conn
            .query_row(
                "SELECT title FROM tasks WHERE id = 'preserved-task'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(snap_version, 4);
        assert_eq!(snap_title, "Preserve this task");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&snapshot).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
    }

    #[test]
    fn enforces_v5_task_check_constraints_against_direct_sql_inserts() {
        let database = EncryptedDatabase::open(":memory:", "constraints-test-key").unwrap();
        let conn = database.connection();

        let long_title = "a".repeat(121);
        let long_category = "c".repeat(61);
        let long_description = "d".repeat(1001);

        // Blank title
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, category, progress, status) VALUES ('t1', '   ', 'Trabalho', 0, 'not_started')",
            [],
        ).is_err());
        // >120 char title
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, category, progress, status) VALUES ('t2', ?1, 'Trabalho', 0, 'not_started')",
            [&long_title],
        ).is_err());
        // Blank category
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, category, progress, status) VALUES ('t3', 'Valid', '  ', 0, 'not_started')",
            [],
        ).is_err());
        // >60 char category
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, category, progress, status) VALUES ('t4', 'Valid', ?1, 0, 'not_started')",
            [&long_category],
        ).is_err());
        // >1000 char description
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, description, category, progress, status) VALUES ('t5', 'Valid', ?1, 'Trabalho', 0, 'not_started')",
            [&long_description],
        ).is_err());
        // Malformed due_at
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, category, progress, status, due_at) VALUES ('t6', 'Valid', 'Trabalho', 0, 'not_started', 'not-a-date')",
            [],
        ).is_err());

        // Valid insert succeeds
        assert!(conn.execute(
            "INSERT INTO tasks (id, title, description, category, progress, status, due_at) VALUES ('t7', 'Valid', 'Short note', 'Trabalho', 50, 'in_progress', '2026-12-30T15:30:00')",
            [],
        ).is_ok());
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

    #[cfg(unix)]
    #[test]
    fn ensures_preexisting_app_directory_is_tightened_to_0700_and_rejects_symlinks() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let existing_dir = directory.path().join("app-data");
        std::fs::create_dir(&existing_dir).unwrap();
        std::fs::set_permissions(&existing_dir, std::fs::Permissions::from_mode(0o755)).unwrap();

        super::ensure_private_directory(&existing_dir).unwrap();
        let mode = std::fs::metadata(&existing_dir)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o700);

        let symlink_dir = directory.path().join("linked-dir");
        std::os::unix::fs::symlink(&existing_dir, &symlink_dir).unwrap();
        assert!(super::ensure_private_directory(&symlink_dir).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_on_database_and_dangling_tmp_symlink_on_backup_export() {
        let directory = tempfile::tempdir().unwrap();
        let target = directory.path().join("outside-target.sqlite3");
        let db_symlink = directory.path().join("linked.sqlite3");
        std::os::unix::fs::symlink(&target, &db_symlink).unwrap();

        assert!(EncryptedDatabase::open(&db_symlink, "symlink-test-key").is_err());
        assert!(!target.exists());

        let real_db_path = directory.path().join("real.sqlite3");
        let database = EncryptedDatabase::open(&real_db_path, "symlink-test-key").unwrap();
        let destination = directory.path().join("backups/export.sqlite3");
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();

        let dangling_tmp_target = directory.path().join("hijacked.sqlite3");
        let tmp_symlink = directory.path().join("backups/export.sqlite3.tmp");
        std::os::unix::fs::symlink(&dangling_tmp_target, &tmp_symlink).unwrap();

        let export_err = super::export_encrypted_sqlite_snapshot(
            database.connection(),
            &destination,
            "recovery-passphrase-123",
            LATEST_SCHEMA_VERSION,
        );
        assert!(export_err.is_err());
        assert!(!dangling_tmp_target.exists());
        assert!(!destination.exists());

        std::fs::remove_file(&tmp_symlink).unwrap();
        let dest_symlink = directory.path().join("backups/linked-dest.sqlite3");
        std::os::unix::fs::symlink(&dangling_tmp_target, &dest_symlink).unwrap();
        let dest_err = super::export_encrypted_sqlite_snapshot(
            database.connection(),
            &dest_symlink,
            "recovery-passphrase-123",
            LATEST_SCHEMA_VERSION,
        );
        assert!(dest_err.is_err());
        assert!(!dangling_tmp_target.exists());
    }

    #[test]
    fn cleans_up_pre_migration_snapshot_on_subsequent_healthy_open() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("cleanup-v4.sqlite3");
        {
            let connection = Connection::open(&path).unwrap();
            connection
                .pragma_update(None, "key", "snapshot-cleanup-key")
                .unwrap();
            connection.execute_batch(super::INITIAL_SCHEMA).unwrap();
            connection
                .execute_batch(super::REFERENCE_DATA_SCHEMA)
                .unwrap();
            connection
                .execute_batch(super::NOTIFICATION_CATEGORY_SCHEMA)
                .unwrap();
            connection
                .execute_batch(super::DELIVERED_REMINDERS_SCHEMA)
                .unwrap();
            connection.pragma_update(None, "user_version", 4).unwrap();
        }

        // Upgrade open creates the snapshot and leaves it intact for rollback safety.
        let upgraded = EncryptedDatabase::open(&path, "snapshot-cleanup-key").unwrap();
        let snapshot = pre_migration_snapshot_path(&path, LATEST_SCHEMA_VERSION);
        assert!(snapshot.is_file());
        drop(upgraded);

        #[cfg(unix)]
        let symlink_target = {
            let target = directory.path().join("keep-me.sqlite3");
            std::fs::write(&target, b"preserve").unwrap();
            let linked_snapshot = pre_migration_snapshot_path(&path, LATEST_SCHEMA_VERSION - 1);
            std::os::unix::fs::symlink(&target, &linked_snapshot).unwrap();
            target
        };

        // Subsequent healthy open verifies `PRAGMA quick_check` and removes stale regular snapshots.
        let reopened = EncryptedDatabase::open(&path, "snapshot-cleanup-key").unwrap();
        assert!(!snapshot.exists());
        drop(reopened);

        #[cfg(unix)]
        {
            assert!(symlink_target.is_file());
            assert_eq!(std::fs::read(&symlink_target).unwrap(), b"preserve");
        }
    }

    #[test]
    fn key_setup_error_never_leaks_secret_key() {
        let secret = "super-secret-0123456789abcdef\0bad";
        let err = EncryptedDatabase::open(":memory:", secret).err().unwrap();
        assert!(matches!(err, DatabaseError::KeySetupFailed));
        assert!(!err.to_string().contains("super-secret"));
        assert!(!format!("{err:?}").contains("super-secret"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_sidecar_symlink_without_changing_target_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let directory = tempfile::tempdir().unwrap();
        let external_target = directory.path().join("external.txt");
        std::fs::write(&external_target, b"keep-mode").unwrap();
        std::fs::set_permissions(&external_target, std::fs::Permissions::from_mode(0o644)).unwrap();

        let db_path = directory.path().join("teteloso.sqlite3");
        let wal_symlink = directory.path().join("teteloso.sqlite3-wal");
        std::os::unix::fs::symlink(&external_target, &wal_symlink).unwrap();

        assert!(EncryptedDatabase::open(&db_path, "sidecar-symlink-key").is_err());
        super::restrict_database_file_permissions(&db_path).unwrap();

        let mode = std::fs::metadata(&external_target)
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o644);
    }
}
