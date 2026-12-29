use thiserror::Error;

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
    #[error("backup recovery passphrase must be at least 12 characters")]
    InvalidBackupPassphrase,
}

#[cfg(test)]
mod tests {
    use super::{DomainError, ProgressPercentage};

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
}
