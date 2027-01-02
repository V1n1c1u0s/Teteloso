use std::collections::HashSet;

use thiserror::Error;

pub const MIN_BACKUP_PASSPHRASE_CHARS: usize = 12;
pub const MAX_BACKUP_PASSPHRASE_CHARS: usize = 128;
const MIN_BACKUP_PASSPHRASE_DISTINCT_CHARS: usize = 6;
const MIN_BACKUP_PASSPHRASE_WORDS: usize = 4;

/// Validates a user-supplied backup recovery passphrase without mutating it.
/// Rejects leading/trailing whitespace, control characters, out-of-range lengths,
/// and low-diversity strings so offline-copied SQLCipher backups resist weak-passphrase guessing
/// while keeping exact character-for-character consistency with CLI SQLCipher recovery.
pub fn validate_backup_passphrase(passphrase: &str) -> Result<(), DomainError> {
    if passphrase != passphrase.trim() {
        return Err(DomainError::InvalidBackupPassphrase);
    }
    if passphrase
        .chars()
        .any(|ch| ch.is_control() || ch == '\u{FEFF}')
    {
        return Err(DomainError::InvalidBackupPassphrase);
    }

    let char_count = passphrase.chars().count();
    if !(MIN_BACKUP_PASSPHRASE_CHARS..=MAX_BACKUP_PASSPHRASE_CHARS).contains(&char_count) {
        return Err(DomainError::InvalidBackupPassphrase);
    }

    let distinct: HashSet<char> = passphrase.chars().collect();
    if distinct.len() < MIN_BACKUP_PASSPHRASE_DISTINCT_CHARS {
        return Err(DomainError::InvalidBackupPassphrase);
    }

    let word_count = passphrase.split_whitespace().count();
    let has_lower = passphrase.chars().any(char::is_lowercase);
    let has_upper = passphrase.chars().any(char::is_uppercase);
    let has_digit = passphrase.chars().any(|ch| ch.is_ascii_digit());
    let has_symbol = passphrase
        .chars()
        .any(|ch| !ch.is_alphanumeric() && !ch.is_whitespace());
    let class_count = usize::from(has_lower)
        + usize::from(has_upper)
        + usize::from(has_digit)
        + usize::from(has_symbol);

    if word_count < MIN_BACKUP_PASSPHRASE_WORDS && class_count < 2 {
        return Err(DomainError::InvalidBackupPassphrase);
    }

    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgressPercentage(u8);

impl ProgressPercentage {
    pub fn new(value: u8) -> Result<Self, DomainError> {
        if value <= 100 {
            Ok(Self(value))
        } else {
            Err(DomainError::InvalidProgress(value))
        }
    }

    pub fn value(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("progress must be between 0 and 100, received {0}")]
    InvalidProgress(u8),
    #[error("task title is required and must not exceed 120 characters")]
    InvalidTaskTitle,
    #[error("task category is required and must not exceed 60 characters")]
    InvalidTaskCategory,
    #[error("task description must not exceed 1000 characters")]
    InvalidTaskDescription,
    #[error("task due date is invalid")]
    InvalidDueDate,
    #[error("task tags must be unique, non-empty, and at most 40 characters each (maximum 10)")]
    InvalidTaskTags,
    #[error("calendar event title is required and must not exceed 120 characters")]
    InvalidEventTitle,
    #[error("calendar event category is required and must not exceed 60 characters")]
    InvalidEventCategory,
    #[error("calendar event description must not exceed 1000 characters")]
    InvalidEventDescription,
    #[error("calendar event date range or reminder is invalid")]
    InvalidEventSchedule,
    #[error(
        "backup recovery passphrase must be 12-128 trimmed characters with sufficient diversity"
    )]
    InvalidBackupPassphrase,
    #[error("backup creation is rate-limited; retry after {retry_after_seconds} seconds")]
    BackupRateLimited { retry_after_seconds: u64 },
}

#[cfg(test)]
mod tests {
    use super::{validate_backup_passphrase, DomainError, ProgressPercentage};

    #[test]
    fn accepts_progress_boundaries() {
        assert_eq!(ProgressPercentage::new(0).unwrap().value(), 0);
        assert_eq!(ProgressPercentage::new(100).unwrap().value(), 100);
    }

    #[test]
    fn rejects_progress_above_one_hundred() {
        assert_eq!(
            ProgressPercentage::new(101),
            Err(DomainError::InvalidProgress(101))
        );
    }

    #[test]
    fn validates_backup_passphrase_length_whitespace_and_diversity() {
        for valid in [
            "strong-recovery-passphrase-2026",
            "frase-chave-segura-2026",
            "cafe livro nuvem pedra",
            "MinhaSenha2026",
            "😀😀😀😀😀😀aA1!2@",
            "abcdefghijkⅠ", // Unicode Uppercase (Nl) + lowercase
            "ABCDEFGHJKLª", // Unicode Lowercase (Lo) + uppercase
            "cafe\u{00A0}livro\u{2003}nuvem\u{00A0}pedra", // Unicode White_Space separators
        ] {
            assert_eq!(
                validate_backup_passphrase(valid),
                Ok(()),
                "expected valid passphrase: {valid:?}"
            );
        }

        let too_long = format!("Aa1!{}", "b".repeat(125));
        for invalid in [
            "short",
            " 1234567890ab",
            "1234567890ab ",
            " 1234567890ab ",
            "\u{00A0}MinhaSenha2026",
            "MinhaSenha2026\u{2003}",
            "\u{FEFF}MinhaSenha2026",
            "Minha\u{FEFF}Senha2026",
            "aaaaaaaaaaaa",
            "abababababab",
            "123456789012",
            "abcdefghijkl",
            "abcdefghijkª", // Both are Unicode Lowercase -> only 1 class, < 4 words
            "ab\ncdefgh12345",
            "ab\tcdefgh12345",
            "😀😀😀😀😀aA1!2",
            too_long.as_str(),
        ] {
            assert_eq!(
                validate_backup_passphrase(invalid),
                Err(DomainError::InvalidBackupPassphrase),
                "expected invalid passphrase: {invalid:?}"
            );
        }
    }
}
